//! Ranks the players of a league over a season (ADR-005).

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::player::PlayerId;

/// One line of the ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    /// Starts at 1. Players with the same points share a position, and the next position skips
    /// the shared places: 1, 2, 2, 4.
    pub position: usize,
    pub player: PlayerId,
    /// Can be below zero, because a league can give negative points.
    pub points: i64,
}

/// Ranks `players` by their points in all races that count, the most points first.
///
/// `race_points` holds the total of each scored race per player, as in [`Breakdown::total`]. Which
/// races count is decided before this (ADR-005). Points of someone who is not in `players` are
/// left out. Within a shared position, the lowest `PlayerId` comes first.
///
/// [`Breakdown::total`]: crate::score_calculator::Breakdown::total
pub fn rank(
    players: impl IntoIterator<Item = PlayerId>,
    race_points: impl IntoIterator<Item = (PlayerId, i64)>,
) -> Vec<Standing> {
    let mut totals: BTreeMap<PlayerId, i64> =
        players.into_iter().map(|player| (player, 0)).collect();
    for (player, points) in race_points {
        if let Some(total) = totals.get_mut(&player) {
            *total += points;
        }
    }

    // The map is in PlayerId order and this sort is stable, so equal points keep that order.
    let mut by_points: Vec<(PlayerId, i64)> = totals.into_iter().collect();
    by_points.sort_by_key(|&(_, points)| Reverse(points));

    let mut standings: Vec<Standing> = Vec::with_capacity(by_points.len());
    for (index, (player, points)) in by_points.into_iter().enumerate() {
        let position = match standings.last() {
            Some(previous) if previous.points == points => previous.position,
            _ => index + 1,
        };
        standings.push(Standing {
            position,
            player,
            points,
        });
    }
    standings
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANNA: PlayerId = PlayerId::new(1);
    const BRAM: PlayerId = PlayerId::new(2);
    const CEM: PlayerId = PlayerId::new(3);
    const DEWI: PlayerId = PlayerId::new(4);

    /// The ranking as (position, player, points), to keep the expected values short.
    fn ranking<const N: usize, const M: usize>(
        players: [PlayerId; N],
        race_points: [(PlayerId, i64); M],
    ) -> Vec<(usize, PlayerId, i64)> {
        rank(players, race_points)
            .into_iter()
            .map(|standing| (standing.position, standing.player, standing.points))
            .collect()
    }

    #[test]
    fn players_with_the_same_points_share_a_position() {
        let ranking = ranking(
            [ANNA, BRAM, CEM, DEWI],
            [(DEWI, 30), (CEM, 20), (ANNA, 10), (BRAM, 20)],
        );

        assert_eq!(
            ranking,
            [(1, DEWI, 30), (2, BRAM, 20), (2, CEM, 20), (4, ANNA, 10)]
        );
    }

    #[test]
    fn a_player_without_predictions_is_listed_with_zero_points() {
        let ranking = ranking([ANNA, BRAM], [(BRAM, 12)]);

        assert_eq!(ranking, [(1, BRAM, 12), (2, ANNA, 0)]);
    }

    #[test]
    fn negative_points_rank_below_zero() {
        let ranking = ranking([ANNA, BRAM, CEM, DEWI], [(ANNA, -10), (BRAM, 5), (CEM, -3)]);

        assert_eq!(
            ranking,
            [(1, BRAM, 5), (2, DEWI, 0), (3, CEM, -3), (4, ANNA, -10)]
        );
    }

    /// A sprint is a race of its own (ADR-004), so a sprint weekend gives two scores.
    #[test]
    fn the_points_of_every_race_add_up() {
        let ranking = ranking(
            [ANNA, BRAM],
            [(ANNA, 14), (BRAM, 20), (ANNA, 3), (ANNA, -2), (BRAM, 0)],
        );

        assert_eq!(ranking, [(1, BRAM, 20), (2, ANNA, 15)]);
    }

    #[test]
    fn before_the_first_race_everyone_shares_first_place() {
        let ranking = ranking([CEM, ANNA, BRAM], []);

        assert_eq!(ranking, [(1, ANNA, 0), (1, BRAM, 0), (1, CEM, 0)]);
    }

    /// Whether a former member stays on the leaderboard is decided by who is passed in (#29).
    #[test]
    fn points_of_someone_who_is_not_listed_are_left_out() {
        let ranking = ranking([ANNA], [(ANNA, 5), (BRAM, 50)]);

        assert_eq!(ranking, [(1, ANNA, 5)]);
    }

    #[test]
    fn a_league_without_players_has_an_empty_ranking() {
        assert_eq!(ranking([], [(ANNA, 5)]), []);
    }
}
