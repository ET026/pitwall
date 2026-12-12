use super::Hit;
use crate::prediction::Prediction;
use crate::race_result::RaceResult;

pub(super) fn evaluate(prediction: &Prediction, result: &RaceResult) -> Vec<Hit> {
    prediction
        .top_three
        .positions()
        .filter(|(driver, predicted)| {
            result
                .classification
                .position_of(*driver)
                .is_some_and(|actual| actual <= 3 && actual != *predicted)
        })
        .map(|(driver, _)| Hit { driver })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::top_three_exact;
    use crate::testing::{HAM, LEC, NOR, VER, finished, predict};

    /// The example from ADR-001.
    #[test]
    fn hits_three_times_when_the_right_drivers_are_all_in_another_place() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([NOR, LEC, VER])),
            [
                Hit { driver: VER },
                Hit { driver: NOR },
                Hit { driver: LEC }
            ]
        );
    }

    #[test]
    fn misses_a_driver_in_the_exact_position() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, NOR, LEC])),
            []
        );
    }

    #[test]
    fn misses_a_driver_who_finished_outside_the_top_three() {
        assert_eq!(
            evaluate(&predict(VER, NOR, LEC), &finished([VER, NOR, HAM, LEC])),
            []
        );
    }

    /// Checked for every possible top three out of four drivers.
    #[test]
    fn never_hits_the_same_driver_as_the_exact_rule() {
        let drivers = [VER, NOR, LEC, HAM];
        let result = finished(drivers);

        for first in drivers {
            for second in drivers.into_iter().filter(|driver| *driver != first) {
                for third in drivers
                    .into_iter()
                    .filter(|driver| ![first, second].contains(driver))
                {
                    let prediction = predict(first, second, third);
                    let exact = top_three_exact::evaluate(&prediction, &result);

                    assert!(
                        evaluate(&prediction, &result)
                            .iter()
                            .all(|hit| !exact.contains(hit)),
                        "{prediction:?}"
                    );
                }
            }
        }
    }
}
