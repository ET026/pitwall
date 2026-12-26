//! The fixtures are a few rows of real OpenF1 responses. Nothing here calls the real API.

use app::services::openf1::{Lap, OpenF1Client, SessionResult};
use laravel::http::client::{self, HttpFake};
use laravel::testing::prelude::*;

fn openf1_answers(status: u16, body: &str) -> HttpFake {
    client::fake().with(
        "*",
        client::response()
            .status(status)
            .header("content-type", "application/json")
            .body(body.to_owned()),
    )
}

#[laravel::test]
async fn meetings_have_their_dates(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, include_str!("fixtures/openf1/meetings.json"));

    let meetings = app.resolve::<OpenF1Client>().await.meetings(2027).await?;

    assert_eq!(meetings.len(), 2);
    assert_eq!(meetings[0].meeting_name, "Pre-Season Testing");
    assert_eq!(meetings[1].meeting_name, "Bahrain Grand Prix");
    assert_eq!(meetings[1].date_start.to_string(), "2027-03-12T11:30:00Z");
    assert!(!meetings[1].is_cancelled);
    http.assert_sent(|request| request.url() == "https://openf1.test/v1/meetings?year=2027");

    Ok(())
}

#[laravel::test]
async fn sessions_belong_to_a_meeting(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, include_str!("fixtures/openf1/sessions.json"));

    let sessions = app.resolve::<OpenF1Client>().await.sessions(2025).await?;

    let names: Vec<_> = sessions.iter().map(|s| s.session_name.as_str()).collect();
    assert_eq!(names, ["Practice 1", "Qualifying", "Race"]);
    assert!(sessions.iter().all(|s| s.meeting_key == 1267));
    assert_eq!(sessions[0].date_start.to_string(), "2025-08-29T10:30:00Z");
    http.assert_sent(|request| request.url().ends_with("/v1/sessions?year=2025"));

    Ok(())
}

#[laravel::test]
async fn drivers_have_a_team(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, include_str!("fixtures/openf1/drivers.json"));

    let drivers = app.resolve::<OpenF1Client>().await.drivers(9920).await?;

    assert_eq!(drivers.len(), 1);
    assert_eq!(drivers[0].driver_number, 43);
    assert_eq!(drivers[0].full_name, "Franco COLAPINTO");
    assert_eq!(drivers[0].team_name.as_deref(), Some("Alpine"));
    http.assert_sent(|request| request.url().ends_with("/v1/drivers?session_key=9920"));

    Ok(())
}

#[laravel::test]
async fn a_retired_driver_has_no_position(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, include_str!("fixtures/openf1/race_results.json"));

    let results = app.resolve::<OpenF1Client>().await.session_results(9920).await?;

    assert_eq!(
        results,
        [
            SessionResult {
                driver_number: 81,
                position: Some(1),
                dnf: false,
                dns: false,
                dsq: false,
            },
            SessionResult {
                driver_number: 16,
                position: None,
                dnf: true,
                dns: false,
                dsq: false,
            },
        ]
    );
    http.assert_sent(|request| request.url().ends_with("/v1/session_result?session_key=9920"));

    Ok(())
}

/// Qualifying has a list of times where a race has one, and no points.
#[laravel::test]
async fn qualifying_has_the_same_kind_of_result(app: Application) -> laravel::Result<()> {
    let _http = openf1_answers(200, include_str!("fixtures/openf1/qualifying_results.json"));

    let results = app.resolve::<OpenF1Client>().await.session_results(9916).await?;

    assert_eq!(results[0].position, Some(1));
    assert_eq!(results[1].position, None);

    Ok(())
}

#[laravel::test]
async fn a_text_instead_of_a_position_is_no_position(app: Application) -> laravel::Result<()> {
    let _http = openf1_answers(200, include_str!("fixtures/openf1/text_position.json"));

    let results = app.resolve::<OpenF1Client>().await.session_results(11384).await?;

    assert_eq!(results[0].driver_number, 6);
    assert_eq!(results[0].position, None);

    Ok(())
}

#[laravel::test]
async fn a_lap_time_can_be_missing(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, include_str!("fixtures/openf1/laps.json"));

    let laps = app.resolve::<OpenF1Client>().await.laps(9920).await?;

    assert_eq!(laps[0].lap_duration, None);
    assert_eq!(
        laps[1],
        Lap {
            driver_number: 1,
            lap_number: 2,
            lap_duration: Some(76.304),
            is_pit_out_lap: false,
        }
    );
    http.assert_sent(|request| request.url().ends_with("/v1/laps?session_key=9920"));

    Ok(())
}

#[laravel::test]
async fn an_unknown_field_is_ignored(app: Application) -> laravel::Result<()> {
    let _http = openf1_answers(
        200,
        r#"[{"driver_number": 1, "lap_number": 2, "lap_duration": 76.304,
             "is_pit_out_lap": false, "added_next_season": {"anything": [1, 2]}}]"#,
    );

    let laps = app.resolve::<OpenF1Client>().await.laps(9920).await?;

    assert_eq!(laps.len(), 1);

    Ok(())
}

#[laravel::test]
async fn no_results_is_an_empty_list(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(404, include_str!("fixtures/openf1/no_results.json"));

    let meetings = app.resolve::<OpenF1Client>().await.meetings(1999).await?;

    assert_eq!(meetings, []);
    http.assert_sent_count(1);

    Ok(())
}

/// Otherwise a wrong base URL would look like a season without races.
#[laravel::test]
async fn any_other_404_is_an_error(app: Application) {
    let _http = openf1_answers(404, r#"{"detail":"Not Found"}"#);

    let openf1 = app.resolve::<OpenF1Client>().await;

    assert!(openf1.meetings(2027).await.is_err());
}

fn with_a_mirror() -> Application {
    app::testing::configure()
        .with_env("OPENF1_BASE_URL", "https://mirror.example/openf1")
        .create()
}

#[laravel::test(app = with_a_mirror)]
async fn the_base_url_is_configurable(app: Application) -> laravel::Result<()> {
    let http = openf1_answers(200, "[]");

    app.resolve::<OpenF1Client>().await.meetings(2027).await?;

    http.assert_sent(|request| request.url() == "https://mirror.example/openf1/meetings?year=2027");

    Ok(())
}
