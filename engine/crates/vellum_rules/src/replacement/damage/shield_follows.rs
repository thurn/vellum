//! What a prevention shield that is not used up does for each 1 damage "prevented this way"
//! ([`ShieldFilter::Follows`](crate::state::ShieldFilter::Follows)): it puts counters on the permanent
//! it is on, or gives the player who made it life.
//!
//! Implements: none. The module of prevented damage carries out what follows.

use super::{Change, Follows, shown_of};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ShieldAt, ShieldFollow, State};
use crate::table::GameTable;

/// What `shield` does to damage that can be prevented, and the object shown for it to a player who
/// chooses an order. The shield of a player who has left the game still prevents the damage of a
/// group of permanents, and nobody gains life for it.
pub(super) fn change<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    shield: &ShieldAt<L>,
    follow: ShieldFollow,
    preventable: bool,
) -> Result<(Change, Option<L::Slot>), Full> {
    let (follows, you) = match (follow, shield.player) {
        (ShieldFollow::Counters { kind, by }, _) => (Follows::Counters(kind), by),
        (ShieldFollow::CountersOfDamage { kind, by }, _) => {
            let shown = shown_of(s, t, shield.source, Some(by))?;
            return Ok((
                Change::PreventByShieldAndThen {
                    follows: Follows::Counters(kind),
                    you: by,
                    prevents: preventable,
                },
                shown,
            ));
        }
        (ShieldFollow::GainLife(_), Some(you)) if s.players().contains(you) => {
            (Follows::GainLife, you)
        }
        (ShieldFollow::GainLife(_), _) => return Ok((Change::PreventAll, None)),
        // A shield of an amount, which is used up as it prevents.
        (ShieldFollow::GainLifeBy(by), _) => {
            let shown = shown_of(s, t, shield.source, Some(by))?;
            return Ok((Change::PreventLinked, shown));
        }
    };
    let shown = shown_of(s, t, shield.source, Some(you))?;
    Ok((
        Change::PreventByShieldAndThen {
            follows,
            you,
            prevents: true,
        },
        shown,
    ))
}

/// Whether `change` is by a shield that gives `affected`, the player who chooses the order of the
/// effects, something for the damage: counters on their permanent, or life of their own.
pub(super) fn gives(change: Change, affected: Seat) -> bool {
    if let Change::PreventByShieldAndThen { follows, you, .. } = change {
        follows != Follows::GainLife || you == affected
    } else {
        false
    }
}

/// Whether `change` is by a shield that gives another player than `affected` life for the damage.
pub(super) fn gives_another(change: Change, affected: Seat) -> bool {
    is_one(change) && !gives(change, affected)
}

/// Whether `change` is by one of these shields.
fn is_one(change: Change) -> bool {
    matches!(change, Change::PreventByShieldAndThen { .. })
}
