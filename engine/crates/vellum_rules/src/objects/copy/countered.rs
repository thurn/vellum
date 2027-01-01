//! A copy of the spell its instruction counters, where
//! [`vellum_card::StackEffect::CounterThenMayCopy`] says "you may copy the spell countered this
//! way".
//!
//! Implements: none. Applies the parent module's rules to a spell its instruction counters.

use vellum_card::{Amount, Condition, ModePicks, Objects};
use vellum_kernel::Number as _;
use vellum_kernel::memos::Memo;

use super::{Copies, refuses_copies};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting;
use crate::interpret::{Outcome, Run, agrees};
use crate::layout::{Layout, Queue as _};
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
    let kicked = casting::times_kicked(s, t, slot);
    let repeated = casting::repeated::paid(s, t, slot);
    let paid_counters = casting::pay_more_for_counters::paid(s, t, slot);
    let spliced = casting::splice::kept(s, t, slot)?;
    let gift = casting::gift::promised(s, t, slot);
    let countered = crate::actions::counter::instruction(run, spell)?;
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
    // The choices that a spell remembers apart from its stack entry left with it.
    let s = &mut *run.game().state;
    while let Some(slot) = made.min(|slot| slot) {
        made.remove(slot);
        if !kicked.is_zero() {
            s.remember(slot, Memo::Kicked(kicked))?;
        }
        casting::repeated::give(s, &repeated, slot)?;
        casting::pay_more_for_counters::give(s, &paid_counters, slot)?;
        casting::splice::give(s, spliced.as_slice(), slot)?;
        if let Some(opponent) = gift
            && s.gift_to(slot).is_none()
        {
            s.remember(slot, Memo::GiftTo(opponent))?;
        }
    }
    Ok(countered)
}
