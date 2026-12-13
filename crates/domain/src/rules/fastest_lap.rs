use super::{Hit, hit_if_same};
use crate::prediction::Prediction;
use crate::race_result::RaceResult;

pub(super) fn evaluate(prediction: &Prediction, result: &RaceResult) -> Vec<Hit> {
    hit_if_same(prediction.fastest_lap, result.fastest_lap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::DriverId;
    use crate::race_result::Finish;
    use crate::testing::{HAM, LEC, NOR, VER, finished, finished_with, predict};

    fn judge(guess: Option<DriverId>, actual: Option<DriverId>) -> Vec<Hit> {
        let prediction = Prediction {
            fastest_lap: guess,
            ..predict(VER, NOR, LEC)
        };
        let result = RaceResult {
            fastest_lap: actual,
            ..finished([VER, NOR, LEC])
        };
        evaluate(&prediction, &result)
    }

    #[test]
    fn hits_only_when_the_guess_is_right() {
        assert_eq!(judge(Some(HAM), Some(HAM)), [Hit { driver: HAM }]);
        assert_eq!(judge(Some(HAM), Some(VER)), []);
    }

    #[test]
    fn no_guess_and_an_unknown_answer_do_not_match() {
        assert_eq!(judge(None, Some(VER)), []);
        assert_eq!(judge(Some(VER), None), []);
        assert_eq!(judge(None, None), []);
    }

    #[test]
    fn a_driver_who_retired_can_still_be_right() {
        let prediction = Prediction {
            fastest_lap: Some(HAM),
            ..predict(VER, NOR, LEC)
        };
        let result = RaceResult {
            fastest_lap: Some(HAM),
            ..finished_with([VER, NOR, LEC], [(HAM, Finish::DidNotFinish)])
        };

        assert_eq!(evaluate(&prediction, &result), [Hit { driver: HAM }]);
    }
}
