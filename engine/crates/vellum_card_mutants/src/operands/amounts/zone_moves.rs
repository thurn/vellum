//! Neighbouring values of a tally of moves between zones.

use vellum_card::{Players, Zone, ZoneMoves};

use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Neighbours, leak};

/// The neighbours of a count of moves between zones: from any zone and not one, a creature exiled
/// or put into a hand and not one that died, for its owner and not its controller, and of other
/// objects. Summed over every player, whose move it was makes no difference.
///
/// A count of cards that left a graveyard is of those put into one instead, and of other cards.
pub(super) fn other(who: Players, moves: ZoneMoves) -> Neighbours<ZoneMoves> {
    let elsewhere = false;
    let from = if moves.is_from_graveyard() {
        moves.from
    } else if moves.from.is_some() {
        None
    } else {
        Some(Zone::Battlefield)
    };
    let to = if moves.to == Zone::Graveyard {
        Zone::Hand
    } else {
        Zone::Graveyard
    };
    let mut out: Neighbours<ZoneMoves> = vec![
        (
            format!("from {from:?}"),
            ZoneMoves {
                from,
                elsewhere,
                ..moves
            },
        ),
        (
            "from the battlefield too".to_owned(),
            ZoneMoves { elsewhere, ..moves },
        ),
        (
            format!("to {to:?}"),
            ZoneMoves {
                from: if moves.is_from_graveyard() {
                    None
                } else {
                    moves.from
                },
                to,
                ..moves
            },
        ),
        (
            "counted for its other player".to_owned(),
            ZoneMoves {
                controlled: !moves.controlled,
                ..moves
            },
        ),
    ];
    let controlled = moves.controlled;
    out.retain(|(_, other)| {
        *other != moves
            && other.is_kept()
            && (who != Players::EachPlayer || other.controlled == controlled)
    });
    let scope = if moves.from == Some(Zone::Battlefield) {
        Scope::Battlefield
    } else {
        Scope::Card
    };
    out.extend(
        filters_in(*moves.filter, scope)
            .into_iter()
            .map(|(name, filter)| {
                let filter = leak(filter);
                (name, ZoneMoves { filter, ..moves })
            }),
    );
    out
}
