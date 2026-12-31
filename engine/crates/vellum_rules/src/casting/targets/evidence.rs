//! The targets of a spell whose additional cost is evidence of their total mana value, as "As an
//! additional cost to cast this spell, collect evidence X, where X is the total mana value of the
//! permanents this spell targets." says ([`vellum_card::Measure::TargetsManaValue`]).
//!
//! The targets are chosen first (see CR 601.2c), and the cost is then found from them and locked
//! in (see CR 601.2f). A target that would leave it unpayable is not offered (see [CR 601.2h]):
//! "Unpayable costs can’t be paid." Each permanent counts once, whichever of the spell's targets
//! it is.
//!
//! Implements: none. Reads the targets that the parent module's rules choose.
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::state::{Casting, StackEntry, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{Payability, total_cost};
use super::super::parts::graveyard::{Share, cards};
use super::super::steps::top;
use super::TargetSet;

/// Whether the spell `entry` asks for evidence of its targets.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn asks<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    entry.spell().is_some()
        && (t
            .def(entry.card())
            .face(entry.face())
            .additional_cost
            .iter())
        .any(vellum_card::CostPart::is_evidence_of_targets)
}

/// The permanents that `entry` targets.
fn permanents<L: Layout>(s: &State<L>, entry: &StackEntry<L>) -> Bitboard<L::Slot> {
    (entry.targets.iter())
        .filter_map(|target| target.as_object())
        .map(|object| object.slot)
        .filter(|&slot| s.object(slot).zone() == Zone::Battlefield)
        .collect()
}

fn total<L: Layout>(s: &State<L>, t: &GameTable, permanents: Bitboard<L::Slot>) -> u64 {
    permanents.one_per_stack().fold(0, |total: u64, slot| {
        total.saturating_add(s.mana_value(t, slot))
    })
}

/// Has the spell on top of the stack, whose targets are all chosen, keep the evidence they ask
/// for as its X.
pub(in crate::casting) fn lock_in<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if !asks(t, top(s)) {
        return Ok(());
    }
    let x = total(s, t, permanents(s, top(s)));
    s.announce_x(L::Count::try_from_u64(x).ok_or(Full::here())?);
    Ok(())
}

/// Removes from `set` the permanents that the spell on top of the stack, being cast, could not pay
/// for were it to target them too: those whose mana value no longer fits what its caster's
/// graveyard holds beside the spell's other costs.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    if !asks(t, entry) {
        return Ok(());
    }
    let spell = entry.spell().expect("a spell being cast").slot;
    let face = t.def(entry.card()).face(entry.face());
    let chosen = permanents(s, entry);
    let holds = cards(s, c.player, spell);
    // The mana may need the same cards: delve takes them for it, and a mana ability may exile
    // them.
    let shared = t.can_either(Capability::CardOutlet, Capability::PaysWithObjects);
    let mut objects = Bitboard::EMPTY;
    for slot in set.objects.one_per_stack().sorted(|slot| slot) {
        let mut targeted = chosen;
        if s.object(slot).zone() == Zone::Battlefield {
            targeted.insert(slot);
        }
        let Ok(x) = u8::try_from(total(s, t, targeted)) else {
            continue;
        };
        let share = Share::of_spell(s, t, c.player, spell, face, entry.costs(), x);
        if share.fits(s, t, holds) && (!shared || leaves_mana(s, t, c, x)?) {
            objects.insert(slot);
        }
    }
    set.objects = objects;
    Ok(())
}

/// Whether the caster can still pay the spell's whole cost with evidence `x` among it.
fn leaves_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    x: u8,
) -> Result<bool, Full> {
    let mut after = s.clone();
    after.announce_x(L::Count::from(x));
    let entry = top(&after);
    let cost = total_cost(&after, t, entry, c)?;
    Payability::of(&after, t, entry).covers(&after, t, c, entry, cost)
}
