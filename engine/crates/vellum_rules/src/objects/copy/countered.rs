//! A copy of the spell its instruction counters, where
//! [`vellum_card::StackEffect::CounterThenMayCopy`] says "you may copy the spell countered this
//! way".
//!
//! Implements: none. Applies the parent module's rules to a spell its instruction counters.

use vellum_card::{Amount, Condition, ModePicks, Objects};

use super::{Copies, refuses_copies};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, agrees};
use crate::layout::Layout;
use crate::state::Shares;
use crate::table::Capability;

/// Counters the spell `spell` names. If it was countered and `condition` then holds, the
/// ability's controller may copy it, choosing new targets for the copy. What a copy takes is read
/// before the spell is countered, as its last known information (see CR 608.2h): its copiable values,
/// targets, X, modes and costs paid (see CR 707.10). The outcome is the spell countered.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spell: Objects,
    condition: &'static Condition,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(spell);
    let t = run.game().table;
    let found = (run.state().stack().iter().enumerate())
        .filter_map(|(place, entry)| Some((place, entry, entry.spell()?.slot)))
        .find(|&(.., slot)| named.contains(slot))
        .map(|(place, entry, slot)| (place, entry.clone(), slot));
    let Some((place, original, slot)) = found else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    let what = s.copiable(slot);
    let modes = if t.can(Capability::ModalSpells) {
        s.spell_modes(slot)
    } else {
        ModePicks::default()
    };
    let shares = if t.can(Capability::DividesDamage) {
        s.stack_shares(place)
    } else {
        Shares::default()
    };
    // The choices that a spell remembers apart from its stack entry leave with it, so they are
    // kept for the copy to read.
    let spell_copied = original.spell().and_then(|object| s.spell(object));
    if let Some(copied) = spell_copied {
        run.game().state.record_departed_spell(t, copied)?;
    }
    let countered = crate::actions::counter::instruction(run, spell)?;
    if !countered.did
        && let Some(copied) = spell_copied
    {
        run.game().state.forget_recorded_spell(copied.into());
    }
    // "This spell can't be copied" leaves nothing to offer (see CR 608.2d: "The player can’t
    // choose an option that’s illegal or impossible").
    if !countered.did || refuses_copies(t, &original) || !run.scene().try_holds(condition)? {
        return Ok(countered);
    }
    let you = run.you();
    if !agrees(run, you)? {
        return Ok(countered);
    }
    let copies = Copies {
        count: run.scene().amount(Amount::Fixed(1))?,
        controller: you,
        addition: None,
        loyalty: None,
        words: run.state().entry_words(&run.resolution().entry),
        new_targets: true,
    };
    let mut made = Bitboard::EMPTY;
    copies.make_replaced(run, &original, what, modes, &shares, &mut made)?;
    Ok(countered)
}
