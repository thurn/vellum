//! Shields that do the same as an earlier one, which a player who chooses what applies to damage
//! first is not asked about.
//!
//! Implements: none. Part of the choice of an order that the damage module declares.

use super::{Candidate, Damage, Key, subject};
use crate::layout::Layout;
use crate::state::{ShieldFilter, State};

/// Whether `candidate` is a shield that deals damage back to the controller of the source of `p`
/// ([`ShieldFilter::DealsBack`]), deals it back to that source or its controller
/// ([`ShieldFilter::Reflects`]) or carries out an effect for one player ([`ShieldFilter::ByObject`],
/// [`ShieldFilter::Then`]), and an earlier shield of the same card does so too. The two do the same,
/// so a player who chooses which effect applies first is offered the earlier one alone.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other shield is offered whatever else applies"
)]
pub(super) fn repeats_an_earlier<L: Layout>(
    s: &State<L>,
    p: &Damage<L>,
    candidate: &Candidate<L::Slot>,
) -> bool {
    let Key::Shield(timestamp) = candidate.key else {
        return false;
    };
    // Who gains by the shield, or whose spell deals the damage back, and for that the words the spell
    // is read through, which may name another color.
    let shields = || {
        s.shields_for(subject(p.to), p.source, p.combat)
            .filter_map(|shield| {
                let (you, words) = match shield.shield.filter {
                    ShieldFilter::DealsBack(rider) if rider.source() == p.source => {
                        (Some(rider.you()), Some(rider.at().words))
                    }
                    ShieldFilter::Reflects(_) => (shield.player, None),
                    ShieldFilter::ByObject(rider) if rider.target() == p.source => {
                        (shield.player, None)
                    }
                    ShieldFilter::Then(rider) => (Some(rider.you), None),
                    _ => return None,
                };
                Some((shield.timestamp, (shield.source, you, words)))
            })
    };
    let this = shields().find(|&(began, _)| began == timestamp);
    this.is_some_and(|(_, this)| {
        shields()
            .take_while(|&(began, _)| began != timestamp)
            .any(|(_, earlier)| earlier == this)
    })
}
