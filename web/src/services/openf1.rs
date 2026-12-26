//! Race data from <https://openf1.org>. Every request to OpenF1 goes through [`OpenF1Client`].

use std::time::Duration;

use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client::{self, Error, Response};
use laravel::rate_limit::{self, Limit};
use laravel::task;
use laravel::time::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};

use crate::config::services::OpenF1;

/// The web server, the queue and the scheduler share this count through the cache.
const RATE_LIMIT_KEY: &str = "openf1";

const MAX_ATTEMPTS: u32 = 5;

/// The longest `Retry-After` we wait for. After that the caller gets the error.
const MAX_RETRY_AFTER: Duration = Duration::from_secs(60);

/// A client that stays within the free tier: 3 requests per second and 30 per minute.
///
/// A call can take minutes, because it waits for its turn and for retries. Use it from a job or a
/// command, not from a handler. Give the job a `timeout` of at least 5 minutes per call: the default
/// of 60 seconds stops it before the last retry. Don't call it inside a database transaction either: other
/// processes would not see that a turn was taken until the commit.
pub struct OpenF1Client {
    base_url: String,
    pace: Pace,
}

#[singleton]
async fn openf1_client(config: Section<OpenF1>) -> laravel::Result<OpenF1Client> {
    Ok(OpenF1Client::new(&config.base_url))
}

impl OpenF1Client {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            pace: Pace::FREE_TIER,
        }
    }

    /// The race weekends of a season. Pre-season testing is in here too.
    pub async fn meetings(&self, year: i16) -> laravel::Result<Vec<Meeting>> {
        self.get("/meetings", ("year", year.into())).await
    }

    /// Every session of a season, from practice to race.
    pub async fn sessions(&self, year: i16) -> laravel::Result<Vec<Session>> {
        self.get("/sessions", ("year", year.into())).await
    }

    pub async fn drivers(&self, session_key: i64) -> laravel::Result<Vec<Driver>> {
        self.get("/drivers", ("session_key", session_key)).await
    }

    /// The classification of a session. For qualifying, this is without grid penalties.
    pub async fn session_results(&self, session_key: i64) -> laravel::Result<Vec<SessionResult>> {
        self.get("/session_result", ("session_key", session_key)).await
    }

    /// Every lap of every driver in a session.
    pub async fn laps(&self, session_key: i64) -> laravel::Result<Vec<Lap>> {
        self.get("/laps", ("session_key", session_key)).await
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, filter: (&str, i64)) -> laravel::Result<Vec<T>> {
        let mut attempt = 1;

        loop {
            self.wait_for_turn().await?;

            let response = client::base_url(&self.base_url)
                .get(path)
                .query([filter])
                .accept_json()
                .ensure_successful()
                .await;

            let error = match response {
                Ok(response) => return Ok(response.json()?),
                Err(error) if is_empty_result(&error) => return Ok(Vec::new()),
                Err(error) => error,
            };

            let Some(delay) = self.pace.retry_delay(&error, attempt) else {
                return Err(error.into());
            };
            tracing::warn!(%error, attempt, ?delay, "OpenF1 request failed, trying again");
            task::sleep(delay).await;
            attempt += 1;
        }
    }

    async fn wait_for_turn(&self) -> laravel::Result<()> {
        while let Err(too_soon) = rate_limit::attempt(RATE_LIMIT_KEY, self.pace.limit()).await? {
            task::sleep(too_soon.retry_after()).await;
        }

        Ok(())
    }
}

struct Pace {
    /// The time between the start of two requests.
    spacing: Duration,
    /// The wait before the second attempt. It doubles for every attempt after that.
    first_retry: Duration,
}

impl Pace {
    /// Laravel's `Limit::per_minute(30)` allows a burst of 30 and gives turns back meanwhile, which
    /// adds up to almost 60 in the first minute. One turn at a time never bursts, so it stays under
    /// both limits. The 0.1 second on top of 60 / 30 absorbs differences in network delay.
    ///
    /// The retries wait 75 seconds in total, so that a used up minute is over before the last one.
    const FREE_TIER: Self = Self {
        spacing: Duration::from_millis(2_100),
        first_retry: Duration::from_secs(5),
    };

    fn limit(&self) -> Limit {
        Limit::per(1, self.spacing)
    }

    /// How long to wait before the next attempt, or `None` when trying again makes no sense.
    fn retry_delay(&self, error: &Error, attempt: u32) -> Option<Duration> {
        if attempt >= MAX_ATTEMPTS || !is_temporary(error) {
            return None;
        }

        let backoff = self.first_retry * 2_u32.pow(attempt - 1);
        let asked = error.response().and_then(retry_after).unwrap_or_default();

        (asked <= MAX_RETRY_AFTER).then_some(backoff.max(asked))
    }
}

/// OpenF1 answers 404 when nothing matches. Any other 404 is a real error, such as a wrong base URL.
fn is_empty_result(error: &Error) -> bool {
    #[derive(Deserialize)]
    struct Problem {
        detail: String,
    }

    error.response().is_some_and(|response| {
        response.status() == 404
            && response
                .json::<Problem>()
                .is_ok_and(|problem| problem.detail == "No results found.")
    })
}

fn is_temporary(error: &Error) -> bool {
    match error {
        Error::Connection(_) => true,
        Error::Status(response) => response.server_error() || matches!(response.status().as_u16(), 408 | 429),
        _ => false,
    }
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds: u32 = response.header("retry-after")?.trim().parse().ok()?;

    Some(Duration::from_secs(seconds.into()))
}

/// A race weekend, or pre-season testing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Meeting {
    pub meeting_key: i64,
    pub meeting_name: String,
    pub location: String,
    pub country_name: String,
    pub date_start: Timestamp,
    pub date_end: Timestamp,
    pub year: i16,
    pub is_cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Session {
    pub session_key: i64,
    pub meeting_key: i64,
    /// Such as `Practice 1`, `Sprint Qualifying` or `Race`.
    pub session_name: String,
    /// `Practice`, `Qualifying` or `Race`. A sprint is a `Race` too.
    pub session_type: String,
    pub date_start: Timestamp,
    pub date_end: Timestamp,
    pub is_cancelled: bool,
}

/// A driver as listed for one session.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Driver {
    /// The number on the car. It can go to someone else next season.
    pub driver_number: u32,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub full_name: String,
    pub name_acronym: String,
    pub team_name: Option<String>,
    /// Six hex digits, without a `#`.
    pub team_colour: Option<String>,
}

/// How a session ended for one driver.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SessionResult {
    pub driver_number: u32,
    /// `None` for a driver who was not classified, also when none of the flags below say why.
    #[serde(deserialize_with = "numeric_position")]
    pub position: Option<u8>,
    pub dnf: bool,
    pub dns: bool,
    pub dsq: bool,
}

/// OpenF1 sometimes sends a text, such as `RT` for a driver who retired from qualifying.
fn numeric_position<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u8>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Position {
        Number(u8),
        Text(String),
    }

    Ok(match Option::deserialize(deserializer)? {
        Some(Position::Number(position)) => Some(position),
        Some(Position::Text(text)) => text.parse().ok(),
        None => None,
    })
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lap {
    pub driver_number: u32,
    pub lap_number: u32,
    /// In seconds. `None` when the time is missing.
    pub lap_duration: Option<f64>,
    pub is_pit_out_lap: bool,
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use laravel::testing::prelude::*;
    use serde_json::json;

    use super::*;

    fn fast_client(spacing: u64, first_retry: u64) -> OpenF1Client {
        OpenF1Client {
            base_url: "https://openf1.test/v1".to_owned(),
            pace: Pace {
                spacing: Duration::from_millis(spacing),
                first_retry: Duration::from_millis(first_retry),
            },
        }
    }

    fn millis_since(start: Instant) -> u128 {
        start.elapsed().as_millis()
    }

    #[laravel::test(app = crate::testing::create)]
    async fn the_pace_stays_under_both_limits_of_the_free_tier(app: Application) -> laravel::Result<()> {
        const STEP: usize = 50;
        let mut turns: Vec<usize> = Vec::new();

        app.freeze_time();
        for millis in (0..180_000).step_by(STEP) {
            if rate_limit::attempt(RATE_LIMIT_KEY, Pace::FREE_TIER.limit())
                .await?
                .is_ok()
            {
                turns.push(millis);
            }
            app.travel(50.milliseconds());
        }

        let busiest = |window: usize| {
            turns
                .iter()
                .map(|start| {
                    turns
                        .iter()
                        .filter(|turn| (*start..=start + window).contains(turn))
                        .count()
                })
                .max()
        };
        assert!(busiest(1_000) <= Some(3), "{:?} a second", busiest(1_000));
        assert!(busiest(60_000) <= Some(30), "{:?} a minute", busiest(60_000));
        assert!(turns.len() > 80, "only {} in 3 minutes", turns.len());

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn requests_at_the_same_time_wait_for_each_other(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with("*", json!([]));
        let openf1 = fast_client(100, 1);
        let start = Instant::now();

        task::try_join!(openf1.meetings(2027), openf1.sessions(2027), openf1.laps(1))?;

        http.assert_sent_count(3);
        assert!(millis_since(start) >= 200);

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_temporary_failure_is_tried_again_after_a_growing_delay(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with(
            "*",
            client::sequence()
                .push(client::failed_connection())
                .push(503)
                .push(429)
                .push(json!([])),
        );
        let start = Instant::now();

        fast_client(1, 40).meetings(2027).await?;

        http.assert_sent_count(4);
        assert!(millis_since(start) >= 40 + 80 + 160);

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_retry_waits_for_its_turn_too(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with("*", client::sequence().push(500).push(json!([])));
        let start = Instant::now();

        fast_client(200, 1).meetings(2027).await?;

        http.assert_sent_count(2);
        assert!(millis_since(start) >= 200);

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_retry_waits_as_long_as_openf1_asks(_app: Application) -> laravel::Result<()> {
        let busy = client::response().status(429).header("retry-after", "1");
        let _http = client::fake().with("*", client::sequence().push(busy).push(json!([])));
        let start = Instant::now();

        fast_client(1, 1).meetings(2027).await?;

        assert!(millis_since(start) >= 1_000);

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_very_long_retry_after_is_an_error(_app: Application) {
        let busy = client::response().status(429).header("retry-after", "3600");
        let http = client::fake().with("*", busy);

        assert!(fast_client(1, 1).meetings(2027).await.is_err());
        http.assert_sent_count(1);
    }

    #[laravel::test(app = crate::testing::create)]
    async fn it_gives_up_when_the_failure_stays(_app: Application) {
        let http = client::fake().with("*", 503);

        assert!(fast_client(1, 1).meetings(2027).await.is_err());
        http.assert_sent_count(MAX_ATTEMPTS as usize);
    }

    #[laravel::test(app = crate::testing::create)]
    async fn a_permanent_failure_is_not_tried_again(_app: Application) {
        let http = client::fake().with("*", 401);

        assert!(fast_client(1, 1).meetings(2027).await.is_err());
        http.assert_sent_count(1);
    }
}
