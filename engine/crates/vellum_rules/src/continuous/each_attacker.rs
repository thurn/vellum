//! A modification of attacking creatures that counts something of each one's defending player
//! (see CR 508.5), as Mercadia's Downfall does.
//!
//! Implements: none. The combat module finds the defending player (see CR 508.5).

use vellum_card::{Duration, Modification, Node, Objects, Players};

use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// Whether `modification` counts by the defending player of the creature it applies to.
pub(super) fn counts(modification: &Modification) -> bool {
    let Modification::ModifyPtBy {
        power, toughness, ..
    } = modification
    else {
        return false;
    };
    let mut named = false;
    for amount in [power, toughness] {
        amount.walk(&mut |node| {
            named |= matches!(node, Node::Players(Players::DefendingPlayer));
        });
    }
    named
}

/// The modification of each of `objects` apart, with the numbers of its own defending player.
/// The creatures and the numbers are fixed as this resolves (see CR 611.2c, see CR 608.2h).
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    modifications: &[Modification],
    duration: Duration,
) -> Result<Outcome<L>, Stop> {
    let creatures = run.permanents(objects).slots();
    let outer = run.registers.each;
    for creature in creatures.one_per_stack().sorted(|slot| slot) {
        run.registers.each = Some(creature);
        run.registers.each_attacks = true;
        let done = super::instruction(run, Objects::Each, modifications, duration);
        run.registers.each = outer;
        run.registers.each_attacks = false;
        done?;
    }
    Ok(Outcome::acted_on(run.state(), creatures))
}
