//! An effect that lets a player spend mana of any type on the mana cost of one spell of their choice
//! this turn ([`Governed::SpendAnyTypeForOneSpell`](vellum_card::Governed)): "For one spell this turn,
//! you may spend mana as though it were mana of any type to pay that spell's mana cost."
//!
//! Implements: none. Asks which spell uses the effect up, and applies it as [`super::any_mana`] says.
//!
//! It is not the next spell: every spell that the player casts may use it, until one does. While a
//! spell is announced its caster still may ([`note`]), so every check of what they can pay counts it.
//! The question comes once the total cost is known and before any of it is paid ([`asks`]), only where
//! the effect changes which mana pays. It is not asked where the cost can be paid no other way. The
//! effect pays neither an alternative cost (see [CR 118.9]) nor an additional one (see [CR 118.8]),
//! and each of two activations serves a spell of its own ([`State::use_up_rule`]).
//!
//! [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189

use vellum_card::{Castings, Prompt, Purpose};
use vellum_kernel::reference::Spell;

use super::any_mana::Spends;
use super::costs::total_cost;
use super::extra_payments;
use super::steps::top;
use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{
    CastKind, CastStep, Casting, Continuous, CostChange, Duration, ObjectRef, Pending, RuleKind,
    StackItem, State,
};
use crate::table::GameTable;

/// What such an effect in force for `player` lets them spend on the spell of `face` cast for `costs`,
/// or without paying its mana cost with `free`. One test in a game with no such card.
#[inline]
pub(super) fn offered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    costs: Castings,
    free: bool,
) -> Option<Spends> {
    let of_kind = t.rules_of(RuleKind::SpendAnyTypeForOneSpell);
    if of_kind.is_empty() || free || s.rules_for(player).common(of_kind).is_empty() {
        return None;
    }
    on_mana_cost(t, face, costs)
}

/// Mana of any type for the symbols of the mana cost of `face`, if it is what `costs` pays and has any.
#[cold]
#[inline(never)]
fn on_mana_cost(t: &GameTable, face: &Face, costs: Castings) -> Option<Spends> {
    let cost = face.cost;
    let instead = costs.is_free()
        || costs
            .paid(face, t.keyed_grants())
            .any(vellum_card::CastingOption::is_alternative);
    // {S} is no type of mana.
    if instead || !face.has_mana_cost || cost.payment_symbols() == u64::from(cost.snow()) {
        return None;
    }
    // Where an additional cost has hybrid symbols too, the total cost no longer tells them apart, and
    // they all stay.
    let hybrid = (costs.paid(face, t.keyed_grants()))
        .all(|o| o.cost().hybrid == vellum_card::Hybrid::default());
    Some(Spends::OwnAnyType {
        symbols: cost.symbols,
        hybrid,
    })
}

/// What the spell `object` on the stack was given by such an effect, whether its caster has chosen it
/// or still may.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn of_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
) -> Option<Spends> {
    if t.rules_of(RuleKind::SpendAnyTypeForOneSpell).is_empty() {
        return None;
    }
    s.paid_with_any_type_once(object)?;
    let entry = s.spell_entry(s.spell(object)?)?;
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return None;
    };
    on_mana_cost(t, t.def(card).face(face), costs)
}

/// Notes on `spell`, just put on the stack, that its caster may use such an effect for it. `card` is the
/// spell's.
#[inline]
pub(super) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    (spell, card): (Spell<L>, L::Card),
    (face, costs, free): (&Face, Castings, bool),
) -> Result<(), Full> {
    if offered(s, t, player, face, costs, free).is_some() {
        let change = CostChange::AnyTypeOnce { used: false };
        s.start_effect(card, Continuous::Cost(spell, change), Duration::Indefinite)?;
    }
    Ok(())
}

/// Settles whether the spell being cast uses such an effect, once its total cost is known, or asks its
/// caster ([`CastStep::SpendAnyType`]) where it could be paid either way. Whether it asks.
#[inline]
pub(super) fn asks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<bool, Full> {
    if t.rules_of(RuleKind::SpendAnyTypeForOneSpell).is_empty() || c.kind == CastKind::Activation {
        Ok(false)
    } else {
        settle(s, t, c)
    }
}

#[cold]
#[inline(never)]
fn settle<L: Layout>(s: &mut State<L>, t: &GameTable, c: &mut Casting<L>) -> Result<bool, Full> {
    let Some(object) = top(s).spell() else {
        return Ok(false);
    };
    if s.paid_with_any_type_once(object) != Some(false) {
        return Ok(false);
    }
    let with = total_cost(s, t, top(s), c)?;
    let mut without = s.clone();
    without.settle_any_type_once(object, false);
    if total_cost(&without, t, top(&without), c)? == with {
        // It changes nothing, so it waits for another spell.
        s.settle_any_type_once(object, false);
        return Ok(false);
    }
    if extra_payments::payable(&without, t, &extra_payments::announced(c))? {
        c.step = CastStep::SpendAnyType;
        s.ask(Pending::Casting(*c));
        return Ok(true);
    }
    take(s, t, c.player, object);
    Ok(false)
}

/// The spell uses the effect up.
fn take<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, object: ObjectRef<L>) {
    s.settle_any_type_once(object, true);
    let of_kind = t.rules_of(RuleKind::SpendAnyTypeForOneSpell);
    let in_force = s.rules_for(player).common(of_kind);
    if let Some(rule) = in_force.iter().next() {
        s.use_up_rule(player, rule);
    }
}

/// The question of [`CastStep::SpendAnyType`], about the spell.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(s: &State<L>, c: &Casting<L>) -> Result<Decision<L>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::SpendAnyType);
    let spell = top(s).spell().expect("a spell being cast");
    Ok(
        Decision::options(c.player, DecisionKind::YesNo, options, prompt)
            .about(Bitboard::single(spell.slot)),
    )
}

/// Applies the answer to [`CastStep::SpendAnyType`].
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
) {
    let object = top(s).spell().expect("a spell being cast");
    if option == Some(Opt::Yes) {
        take(s, t, c.player, object);
    } else {
        s.settle_any_type_once(object, false);
    }
    c.step = CastStep::Plan;
}
