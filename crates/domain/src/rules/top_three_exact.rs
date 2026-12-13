use super::Hit;
use crate::prediction::Prediction;
use crate::race_result::RaceResult;

pub(super) fn evaluate(prediction: &Prediction, result: &RaceResult) -> Vec<Hit> {
    prediction
        .top_three
        .positions()
        .filter(|(driver, predicted)| {
            result.classification.position_of(*driver) == Some(*predicted)
        })
        .map(|(driver, _)| Hit { driver })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{HAM, LEC, NOR, VER, finished, predict};

    #[test]
    fn misses_when_nobody_is_in_the_right_place() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([NOR, LEC, VER])),
            []
        );
    }

    #[test]
    fn hits_once_when_the_other_two_swapped() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, LEC, NOR])),
            [Hit { driver: VER }]
        );
    }

    #[test]
    fn hits_twice_when_one_driver_is_not_in_the_top_three() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, NOR, HAM, LEC])),
            [Hit { driver: VER }, Hit { driver: NOR }]
        );
    }

    #[test]
    fn hits_three_times_for_a_perfect_top_three() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, NOR, LEC])),
            [
                Hit { driver: VER },
                Hit { driver: NOR },
                Hit { driver: LEC }
            ]
        );
    }
}
