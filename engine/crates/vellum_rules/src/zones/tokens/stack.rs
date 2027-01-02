//! Stackable token creation predicate and copy-on-write split helpers for `Large` states.
//!
//! Implements: none. Layout optimization for identical battlefield tokens in `State<Large>`.

use vellum_card::{
    AbilityKind, Effect, Governed, Objects, RuleChange, Span, Subtype, Supertypes, Types, When,
    Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::event::Sink;
use vellum_kernel::reference::Permanent;
use vellum_kernel::stacks::{TokenMerge, TokenMultiplicity as _, TriggerBatch as _};

use crate::bitboard::Bitboard;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::query::Copiable;
use crate::state::{Count, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether `rule`, a rule change of a token's own, says the same of a stack of such tokens as of
/// each of them: that the creature itself can't block, which no count or choice enters into.
const fn holds_of_each(rule: &RuleChange) -> bool {
    matches!(rule.what, Governed::Block(Objects::This)) && matches!(rule.when, When::Never)
}

/// Whether tokens of a card of this `shape` may share a slot.
const fn shape_stacks(shape: vellum_card::definition::Shape) -> bool {
    use vellum_card::definition::Shape;
    match shape {
        Shape::Single
        | Shape::Transforming
        | Shape::Modal
        | Shape::Split { .. }
        | Shape::Adventure
        | Shape::Omen
        | Shape::Flip
        | Shape::Meld { .. }
        | Shape::Melded
        | Shape::Designation(_)
        | Shape::Inherent => true,
        // The doors of one of the stacked Rooms could not be unlocked alone. Each prepared token has a
        // copy of its own prepare spell in exile (see CR 723.3c), and casting one copy unprepares one
        // token.
        Shape::Room | Shape::Prepared => false,
    }
}

/// Whether what `ability` says while nothing resolves is the same of a stack of tokens as of each of
/// them. An activated or a triggered ability says nothing then, and the token it resolves for leaves
/// its stack first (`stack::batch::part_one_token`). A static ability holds where it changes its own
/// token's characteristics, has it unable to block or is toxic, and no other is known to.
fn holds_for_a_stack(ability: &vellum_card::Ability) -> bool {
    if ability.rule().is_some_and(|rule| !holds_of_each(rule)) {
        return false;
    }
    match ability.kind() {
        AbilityKind::Spell
        | AbilityKind::Activated
        | AbilityKind::Mana
        | AbilityKind::Triggered => true,
        AbilityKind::Static => match ability.layer() {
            Some(spec) => matches!(spec.affected, Objects::This),
            // Toxic is read of each token that deals combat damage to a player (see CR 702.164c).
            None => ability.rule().is_some() || ability.toxic_value().is_some(),
        },
        AbilityKind::Replacement | AbilityKind::ManaChange => false,
    }
}

/// Whether a batch of identical tokens with copiable values `what` may be represented as one
/// stacked pool slot in layout `L`.
///
/// Always `false` in `Small`, and in a `Large` game whose table has token stacks switched off
/// ([`GameTable::without_batches`]). Otherwise, in `Large`, plain, keyword, activated, triggered,
/// and self-only static (`Objects::This`) tokens stack, and so do those that can't block, provided
/// no self-only static ability grants an ability that would block stacking. Tokens with non-self
/// layer static abilities, champion, replacement effects, other rule changes, or
/// `Capability::ChoosesAsEnters` (such as Auras) allocate individual slots.
#[allow(
    clippy::disallowed_methods,
    reason = "inspecting a token's definition before creation to check stackability"
)]
pub fn can_stack<L: Layout>(t: &GameTable, what: &Copiable<L>) -> bool {
    if !L::Multiplicity::SUPPORTED || !t.batches() {
        return false;
    }
    // Each token granted riot asks its controller about its own counter as it enters.
    // Tokens on a throw mat occupy different cells even when they look alike.
    // Counters that a granted ability has a token enter with are found for one token.
    if t.can(Capability::GrantsEntryChoice)
        || t.can(Capability::GrantsEntryCounters)
        || t.can(Capability::ThrowsOntoTokens)
    {
        return false;
    }
    if !what.may_replace(t).is_empty() || !what.rules(t).iter().all(|id| holds_of_each(t.rule(id)))
    {
        return false;
    }
    // Auras set `Capability::ChoosesAsEnters` because each entering Aura chooses a host.
    if t.subtypes().has(Subtype::Aura).of(what.subtypes(t)) {
        return false;
    }
    // Each battle has a protector of its own, chosen as it enters (see CR 310.9a).
    if what.face(t).types.contains(Types::BATTLE) {
        return false;
    }
    // Damage dealt to one of the stacked planeswalkers splits it off, and its loyalty is compared
    // with what the same object had before (`combat::damage::loyalty_lost`).
    if t.can(Capability::WatchesLoyaltyLost) && what.face(t).types.contains(Types::PLANESWALKER) {
        return false;
    }
    if !shape_stacks(what.shape(t)) {
        return false;
    }
    let notes = t.can(Capability::NotesForSource);
    let remembers_modes = t.can(Capability::RemembersModes);
    let blocks_stack = |face: &vellum_card::Face, a: &vellum_card::Ability| {
        blocks_with_grants(face, a, notes, remembers_modes, 0)
    };
    let face = what.face(t);
    if face.abilities.iter().any(|a| blocks_stack(face, a)) {
        return false;
    }
    for (card, face_ix) in what.merged_faces(t) {
        let face = t.def(card).face(face_ix);
        if face.abilities.iter().any(|a| blocks_stack(face, a)) {
            return false;
        }
    }
    !what.given_abilities(t).any(|(card, face_ix, grant)| {
        let face = t.def(card).face(face_ix);
        blocks_stack(face, &face.grants[grant.index()])
    })
}

/// Whether `ability` on `face` keeps its token out of a stack, following any ability that a
/// self-only static ability grants to itself from `face.grants`.
fn blocks_with_grants(
    face: &vellum_card::Face,
    ability: &vellum_card::Ability,
    notes: bool,
    remembers_modes: bool,
    seen: u64,
) -> bool {
    if !holds_for_a_stack(ability)
        // Each token exiles a card of its own, or is sacrificed alone.
        || ability.is_champion()
        // Each token has the cards that it exiled, and they return as that one leaves.
        || ability.exiles_linked()
        // Each token remembers the modes chosen for its own abilities.
        || (remembers_modes && ability.modes().is_some_and(|modal| modal.choose.unchosen))
        // Each token has its own notes.
        || (notes
            && (ability.notes_creature_type()
                || ability.notes_type_of_another()
                || ability.stores_rolls()
                || ability.notes_life()
                || ability.links_player()))
    {
        return true;
    }
    if matches!(ability.kind(), AbilityKind::Static)
        && let Some(spec) = ability.layer()
    {
        for m in spec.modifications {
            if let vellum_card::Modification::Grant(ix) = *m {
                let i = ix.index();
                if i >= 64 {
                    return true;
                }
                let bit = 1u64 << i;
                if seen & bit == 0
                    && let Some(granted) = face.grants.get(i)
                    && blocks_with_grants(face, granted, notes, remembers_modes, seen | bit)
                {
                    return true;
                }
            }
        }
    }
    false
}

/// How an existing battlefield token with copiable values `what` may coalesce with another
/// identical token slot.
///
/// Tokens that cannot stack return [`TokenMerge::None`]. Tokens with a self-only layer static
/// ability (`Objects::This`) or the `World` supertype keep their timestamp distinct
/// ([`TokenMerge::SameTimestamp`]); every other stackable token's timestamp is never read by
/// the rules and may coalesce across timestamps ([`TokenMerge::AnyTimestamp`]).
#[allow(
    clippy::disallowed_methods,
    reason = "inspecting a token's definition to decide whether its timestamp is observable"
)]
pub(crate) fn merge_policy<L: Layout>(t: &GameTable, what: &Copiable<L>) -> TokenMerge {
    if !can_stack(t, what) {
        return TokenMerge::None;
    }
    if what.supertypes(t).contains(Supertypes::WORLD) {
        return TokenMerge::SameTimestamp;
    }
    let has_layer = |a: &vellum_card::Ability| a.layer().is_some();
    if what.face(t).abilities.iter().any(has_layer)
        || what
            .merged_faces(t)
            .any(|(card, face)| t.def(card).face(face).abilities.iter().any(has_layer))
        || what
            .given_abilities(t)
            .any(|(card, face, grant)| has_layer(&t.def(card).face(face).grants[grant.index()]))
    {
        return TokenMerge::SameTimestamp;
    }
    TokenMerge::AnyTimestamp
}

/// Peels 1 token off `slot` via [`State::split_token_stack`] when `slot` is a stacked token
/// with `multiplicity > 1`, returning the newly allocated single-token slot. Returns `slot`
/// unchanged when unstacked or in `Small`.
#[inline]
pub(crate) fn split_one<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<L::Slot, Full> {
    if L::Multiplicity::SUPPORTED && s.multiplicity(slot) > 1 {
        return s.split_token_first(sink, slot, 1);
    }
    Ok(slot)
}

/// The one token that "that creature" is of a stack whose tokens each triggered the ability, taken off
/// the stack so that an effect on its next damage leaves the others alone: each has an ability of its
/// own that names it. None where `objects` names anything else, or a permanent that is no stack.
pub(crate) fn that_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Option<L::Slot>, Full> {
    if !L::Multiplicity::SUPPORTED || objects != Objects::TriggeredOn {
        return Ok(None);
    }
    let Some(slot) = run.permanents(objects).slots().one_per_stack().sole() else {
        return Ok(None);
    };
    if run.state().multiplicity(slot) < 2 {
        return Ok(None);
    }
    let game = run.game();
    split_one(game.state, game.sink, slot).map(Some)
}

/// Where each token of a stack triggered the resolving ability for itself and fewer copies of it
/// resolve than the stack has tokens, takes one token off and makes it "that creature" for this
/// instruction and those after it. A copy that resolves for the whole stack leaves it whole.
pub(crate) fn bind_that_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<(), Full> {
    if !L::Multiplicity::SUPPORTED || objects != Objects::TriggeredOn {
        return Ok(());
    }
    let resolving = run.resolution();
    if !crate::stack::batch::each_token_triggers(resolving.ability) {
        return Ok(());
    }
    let copies = resolving.entry.batch.count();
    let Some(slot) = run.permanents(objects).slots().one_per_stack().sole() else {
        return Ok(());
    };
    if run.state().multiplicity(slot) <= copies {
        return Ok(());
    }
    if let Some(one) = that_one(run, objects)? {
        run.set_triggered_on(one);
    }
    Ok(())
}

/// The one permanent `objects` names, and none where it names any other number of them, each token
/// of a stack counted. "That creature" may be one token of a stack that is still whole, so there the
/// stack's slot is given.
pub(crate) fn sole_permanent<L: Layout>(run: &Run<'_, '_, L>, objects: Objects) -> Option<L::Slot> {
    let permanents = run.permanents(objects).slots();
    if objects == Objects::TriggeredOn {
        permanents.one_per_stack().sole()
    } else {
        run.state().each_token(permanents).sole()
    }
}

/// The state with one token of the stack in `slot` in a slot of its own, and that slot: what a
/// check of a payment asks of a token whose twins may pay for it, since activating its ability
/// takes it off the stack first. `None` if there is no stack there, or no room to split it.
#[cold]
#[inline(never)]
pub(crate) fn one_apart<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<(State<L>, L::Slot)> {
    if !L::Multiplicity::SUPPORTED || s.multiplicity(slot) <= 1 {
        return None;
    }
    let mut after = s.clone();
    let one = split_one(&mut after, &mut Sink::off(), slot).ok()?;
    Some((after, one))
}

/// Takes up to `most` tokens off each stack of `slots`, for an effect that treats each of them on its
/// own, and returns the slots of those tokens. A stack of no more than `most` comes apart whole, and an
/// object that is no stack is one of those returned.
pub(crate) fn apart<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    slots: Bitboard<L::Slot>,
    most: u64,
) -> Result<Bitboard<L::Slot>, Full> {
    if !L::Multiplicity::SUPPORTED {
        return Ok(if most == 0 { Bitboard::EMPTY } else { slots });
    }
    let mut each = Bitboard::EMPTY;
    for slot in slots.one_per_stack().sorted(|slot| slot) {
        for _ in 0..s.multiplicity(slot).min(most) {
            each.insert(split_one(s, sink, slot)?);
        }
    }
    Ok(each)
}

/// [`split_one`] for a validated battlefield [`Permanent`], returning the peeled single-token
/// permanent when `permanent` was a stack of `multiplicity > 1`.
#[inline]
pub(crate) fn split_permanent<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<Permanent<L>, Full> {
    if L::Multiplicity::SUPPORTED && s.multiplicity(permanent.slot()) > 1 {
        let new_slot = s.split_token_first(sink, permanent.slot(), 1)?;
        return Ok(s
            .permanent_at(new_slot)
            .expect("a newly split token is on the battlefield"));
    }
    Ok(permanent)
}

/// Whether the body of an [`Effect::ForEachObject`] is carried out for one token of a stack at a
/// time: every body but one that only changes [`Objects::Each`]
/// ([`Effect::acts_on_each_of_a_stack`]).
#[inline]
pub(crate) fn is_non_uniform_body(effect: &Effect) -> bool {
    !effect.acts_on_each_of_a_stack()
}

/// Counts `tokens`, which `controller` has just created, for the rest of the turn
/// ([`vellum_card::Tally::TokensCreated`], and [`vellum_card::Tally::CreatedMatching`] for the
/// filters that accept it as it was created), each token of a stack once. It comes before what
/// triggers on creating them, so such an ability counts them too. One load of the table in a game
/// no card of which asks.
#[inline]
pub(super) fn note_created<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    tokens: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let kept = (game.table)
        .tally_place(Count::TokensMade, Span::ThisTurn)
        .is_some();
    if !kept && game.table.tallies().created().is_empty() {
        return Ok(());
    }
    count_created(game, controller, tokens)
}

#[cold]
#[inline(never)]
fn count_created<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    tokens: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let state = game.state();
    // A copy of an Aura with nothing to enchant was never created (see CR 303.4i).
    let made = tokens.filter(|slot| state.object(slot).zone() != Zone::Nowhere);
    let counted = |state: &State<L>, among: Bitboard<L::Slot>| {
        let created = state.each_token(among).count();
        let created = usize::try_from(created).map_err(|_| Full::here())?;
        L::Count::try_from_usize(created).ok_or(Full::here())
    };
    let created = counted(state, made)?;
    let filters = game.table.tallies().created();
    if !filters.is_empty() {
        // A token is judged as it is on the battlefield, under what is in force there.
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        for &(filter, place) in filters {
            let (s, t) = (&*game.state, game.table);
            let accepted = made.filter(|slot| filter.matches(s, t, slot, controller, &Words::NONE));
            let n = counted(s, accepted)?;
            if n != L::Count::ZERO {
                game.state.count_at(t, place, controller, n)?;
            }
        }
    }
    (game.state).count_by(game.table, Count::TokensMade, controller, created)
}
