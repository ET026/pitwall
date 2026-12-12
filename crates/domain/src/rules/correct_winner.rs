use super::Hit;
use crate::prediction::Prediction;
use crate::race_result::RaceResult;

pub(super) fn evaluate(prediction: &Prediction, result: &RaceResult) -> Vec<Hit> {
    let driver = prediction.top_three.winner();
    if result.classification.position_of(driver) == Some(1) {
        vec![Hit { driver }]
    } else {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race_result::Finish;
    use crate::testing::{HAM, LEC, NOR, VER, finished, finished_with, predict};

    #[test]
    fn hits_when_the_predicted_winner_won() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, LEC, NOR])),
            [Hit { driver: VER }]
        );
    }

    #[test]
    fn misses_when_someone_else_won() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([NOR, VER, LEC])),
            []
        );
    }

    #[test]
    fn misses_when_the_predicted_winner_retired() {
        let result = finished_with([NOR, LEC, HAM], [(VER, Finish::DidNotFinish)]);

        assert_eq!(evaluate(&predict(VER, NOR, LEC), &result), []);
    }

    #[test]
    fn follows_a_corrected_result() {
        let prediction = predict(NOR, VER, LEC);
        let on_the_day = finished([VER, NOR, LEC]);
        let after_disqualification = finished_with([NOR, LEC], [(VER, Finish::Disqualified)]);

        assert_eq!(evaluate(&prediction, &on_the_day), []);
        assert_eq!(
            evaluate(&prediction, &after_disqualification),
            [Hit { driver: NOR }]
        );
    }
}
