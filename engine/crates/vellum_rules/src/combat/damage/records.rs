//! What a game with a card that asks keeps of damage as it is dealt: which players were dealt
//! damage this turn, and what dealt it to them or to a permanent.
//!
//! Implements: CR 702.54a

use super::{tokens_dealing, tokens_of};
use crate::departed::departed_matches;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{Count, Memo, ObjectRef, State, Subject};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_card::{Types, Words, Zone};
use vellum_kernel::event::Dealers;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::memos::Met;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// Notes that `player` was dealt damage this turn, for bloodthirst ([CR 702.54a]): "If an
/// opponent was dealt damage this turn, this permanent enters with N +1/+1 counters on it."
/// Only damage more than 0 reaches here, after prevention, and damage to a planeswalker is
/// dealt to the planeswalker, not its controller. The caller asks the table first, so a game
/// with no card that reads the flag pays one test.
///
/// Combat damage is noted too, for a card that asks how much the player was dealt, by what kind
/// or name of creature, or whether its controller dealt some with such a creature. What the source is counts as it deals the damage, so its kinds are read
/// first, while the layer results are still fresh.
///
/// [CR 702.54a]: https://yawgatog.com/resources/magic-rules/#R70254a
#[cold]
#[inline(never)]
pub(super) fn note_dealt_damage<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
    combat: bool,
) -> Result<(), Full> {
    let (s, t) = (&mut *game.state, game.table);
    let creature = t.can(Capability::CountsCreatureDealers) && is_creature(s, source);
    if combat && t.can(Capability::CombatDamageDealt) {
        if s.is_current(source) && s.object(source.slot).on_battlefield() {
            s.note_damager_kinds(t, player, source.slot)?;
            s.note_combat_victim(t, player, source.slot)?;
            if t.can(Capability::ReadsDamagedPlayers) {
                s.remember_combat_damaged(source.slot, player)?;
            }
        }
        s.count_by(t, Count::CombatDamageTaken, player, amount)?;
        s.count_by(t, Count::CombatDamageSinceOwnTurn, player, amount)?;
    }
    if !combat {
        s.count_by(t, Count::NoncombatDamageTaken, player, amount)?;
    }
    s.count_by(t, Count::DamageTaken, player, amount)?;
    s.flag_turn(t, crate::state::TurnFlag::DealtDamage, player);
    if t.can(Capability::DamageToPlayersBySource) {
        note_dealer(game, source, player, amount, creature)?;
    }
    let (s, t) = (&mut *game.state, game.table);
    if t.can(Capability::ReadsDamagedThisGame)
        && s.is_current(source)
        && s.object(source.slot).on_battlefield()
    {
        s.remember_damaged_player(source.slot, player)?;
    }
    if t.can(Capability::AddsUpDamageFrom) {
        add_damage_from(game, source, Subject::Player(player), player, amount)?;
    }
    let (s, t) = (&mut *game.state, game.table);
    if t.can(Capability::ReadsSpellDamage)
        && s.is_current(source)
        && s.object(source.slot).zone() == Zone::Stack
    {
        // What the spell is and who controls it are read as it deals the damage.
        let controller = super::as_counters::source_controller(s, source);
        s.note_spell_damage(t, player, source, controller, &|s, spells| {
            spells.matches(s, t, source.slot, player, &Words::NONE)
        })?;
    }
    Ok(())
}

/// `source`, or, where it is a stack of which only `tokens` tokens deal damage to a player, those
/// tokens split from it, so that what is noted of the damage names them alone
/// ([`Capability::DamageToPlayersBySource`]). Each token of a stack is a source of its own.
#[inline]
pub(super) fn dealing_apart<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    tokens: u64,
) -> Result<ObjectRef<L>, Full> {
    let s = &mut *game.state;
    if !L::Multiplicity::SUPPORTED
        || !game.table.can(Capability::DamageToPlayersBySource)
        || !s.is_current(source)
        || !s.object(source.slot).on_battlefield()
        || s.multiplicity(source.slot) <= tokens
    {
        return Ok(source);
    }
    let apart = s.split_token_stack(game.sink, source.slot, tokens)?;
    Ok(s.object_ref(apart))
}

/// Whether `source`, which deals damage, is a creature, or was one as it last existed on the
/// battlefield (see [CR 608.2h]): "if it's no longer in that zone, or if the effect has moved it from a
/// public zone to a hidden zone, the effect uses the object's last known information." "A
/// creature" is a permanent (see CR 109.2), so a creature card in another zone is none, and
/// neither is a creature spell.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn is_creature<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> bool {
    if s.is_current(source) && !s.object(source.slot).is_phased_out() {
        return s.object(source.slot).on_battlefield()
            && s.derived(source.slot).types.contains(Types::CREATURE);
    }
    (s.last_known(source)).is_some_and(|row| row.derived.types.contains(Types::CREATURE))
}

/// Adds `amount` to the damage `source` has dealt `player` this turn
/// ([`vellum_card::Amount::DamageDealtByThisToPlayerThisTurn`]), and counts the source among the
/// creatures that dealt them damage the first time it does so as a `creature`
/// ([`vellum_card::Tally::DistinctCreaturesDealtDamageTo`]). Each token of a stack is a creature
/// of its own.
#[cold]
#[inline(never)]
fn note_dealer<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
    creature: bool,
) -> Result<(), Full> {
    let s = &mut *game.state;
    let each = each_source_dealt(s, source, amount)?;
    // Of a stack that dealt less damage than it has tokens, some tokens dealt some.
    if each.is_zero() && !creature {
        return Ok(());
    }
    let creatures = if creature {
        let dealers = tokens_dealing::<L>(tokens_of(s, source), amount);
        L::Count::try_from_u64(dealers).ok_or(Full::here())?
    } else {
        L::Count::ZERO
    };
    let new = s.note_damage_to_player(source, player, each, creatures)?;
    if !new.is_zero() {
        s.count_by(game.table, Count::CreaturesDealingDamage, player, new)?;
    }
    Ok(())
}

/// Adds `amount` to the damage `source` has dealt this turn, to a player or a permanent
/// ([`vellum_card::Amount::DamageBySourceThisTurn`]). Only damage left after prevention reaches
/// this point (see [CR 615.6]): "If damage that would be dealt is prevented, it never happens."
///
/// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
#[cold]
#[inline(never)]
pub(super) fn note_dealt<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let each = each_source_dealt(s, source, amount)?;
    if each.is_zero() {
        return Ok(());
    }
    s.note_damage_by(source, each)
}

/// Adds `amount` to the damage `source` has dealt this turn while `controller` controlled it,
/// to a player or a permanent ([`vellum_card::Condition::OneSourceDealtAtLeast`]). Each token of a
/// stack is a source of its own. A source that has left was controlled by whoever last controlled it
/// (see CR 608.2h). Only damage left after prevention reaches this point (see CR 615.6).
#[cold]
#[inline(never)]
pub(super) fn note_dealt_for_controller<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    controller: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    let each = each_source_dealt(s, source, amount)?;
    if each.is_zero() {
        return Ok(());
    }
    s.note_controlled_damage(controller, source, each)
}

/// Notes the most that one source just dealt one permanent or player
/// ([`vellum_card::Amount::GreatestDamageThisTurn`]), of `amount` that `dealers` dealt together. Each
/// token of a stack is a source of its own (see [CR 120.1]): "An object that deals damage is the
/// source of that damage." `on_stack` is the most that one token of a stack was dealt, where the
/// damage went to one. Only damage left after prevention reaches this point (see CR 615.6).
///
/// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
#[cold]
#[inline(never)]
pub(super) fn note_greatest<L: Layout>(
    game: &mut Game<'_, L>,
    amount: L::Count,
    dealers: Dealers<L>,
    on_stack: Option<u64>,
) -> Result<(), Full> {
    // The last token of a stack may have dealt less than the others.
    let each = dealers.each(amount.to_u64()).min(amount.to_u64());
    let most = on_stack.map_or(each, |on_one| each.min(on_one));
    let most = L::Count::try_from_u64(most).ok_or(Full::here())?;
    game.state.note_greatest_damage(game.table, most)
}

/// Adds `amount` to the damage the permanent in `slot` took this turn from sources controlled by
/// `source`'s controller at the time the damage was dealt
/// ([`vellum_card::Amount::DamageTakenFromThisTurn`]).
#[cold]
#[inline(never)]
pub(super) fn note_damage_taken_from<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    slot: L::Slot,
    amount: L::Count,
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    let Some(victim) = s.permanent_at(slot) else {
        return Ok(());
    };
    let by = super::as_counters::source_controller(s, source);
    s.note_damage_taken_from(victim.into(), by, amount)
}

/// Adds `amount`, which `source` dealt the permanent in `slot`, to what sources other than that
/// permanent have dealt it this turn, for each question of the game that takes `source`
/// ([`vellum_card::Amount::DamageTakenThisTurnFrom`]). Its own damage to itself is from no other
/// source.
#[cold]
#[inline(never)]
pub(super) fn note_damage_from_others<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    slot: L::Slot,
    amount: L::Count,
) -> Result<(), Full> {
    let s = &*game.state;
    let Some(victim) = s.permanent_at(slot).map(ObjectRef::from) else {
        return Ok(());
    };
    if victim == source {
        return Ok(());
    }
    let you = s.controller(slot);
    add_damage_from(game, source, Subject::Object(victim), you, amount)
}

/// Adds the damage that `source` deals `victim` to the total of each filter that takes `source` as it
/// is now, or as it last existed (see CR 608.2h), read for `you`.
fn add_damage_from<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    victim: Subject<L>,
    you: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    // The counts of the damage just noted may be read by a static ability, which leaves the
    // layer results stale, and the filters read what the source is.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let t = game.table;
    game.state
        .add_damage_from(t, source, victim, amount, &|s, sources| {
            crate::replacement::damage::accepts_source(s, t, *sources, source, you, &Words::NONE)
        })
}

/// All of the damage that `amount` dealt to `to` is: noncombat damage to a stack of tokens is dealt to
/// each of them, and each token is a permanent of its own (see CR 111.1). Combat damage is of
/// the whole stack already.
#[inline]
pub(crate) fn to_each_token<L: Layout>(
    s: &State<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
) -> L::Count {
    match to {
        Recipient::Permanent(r) if L::Multiplicity::SUPPORTED && !combat && s.is_current(r) => {
            crate::combat::stacks::scale_damage::<L>(amount, s.multiplicity(r.slot))
        }
        Recipient::Permanent(_) | Recipient::Player(_) => amount,
    }
}

/// Notes the `total` damage `source` just dealt, to every token of a stack ([`to_each_token`]), in each
/// of the per-source totals the game keeps (see CR 120.1).
pub(super) fn note_by_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    controller: Option<Seat>,
    total: L::Count,
) -> Result<(), Full> {
    if t.can(Capability::DamageBySource) {
        note_dealt(s, source, total)?;
    }
    // `controller` was read before the damage: by now the layer results may be stale.
    if let Some(controller) = controller.filter(|_| t.can(Capability::DamageByControlledSource)) {
        note_dealt_for_controller(s, source, controller, total)?;
    }
    Ok(())
}

/// What each token of the stack `source` dealt of the `amount` that all of them dealt: each is a
/// source of its own. Any other source dealt all of it.
fn each_source_dealt<L: Layout>(
    s: &State<L>,
    source: ObjectRef<L>,
    amount: L::Count,
) -> Result<L::Count, Full> {
    let tokens = if s.is_current(source) && s.object(source.slot).on_battlefield() {
        s.multiplicity(source.slot).max(1)
    } else {
        1
    };
    L::Count::try_from_u64(amount.to_u64() / tokens).ok_or(Full::here())
}

/// Notes what a card of the game asks of the damage a permanent was dealt this turn: that it was,
/// whether by anything but combat, by what, and how much. The tokens split from a `stacked` permanent note the amount and the kinds
/// of source themselves.
#[inline]
pub(super) fn note_permanent<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    slot: L::Slot,
    amount: L::Count,
    combat: bool,
    stacked: bool,
) -> Result<(), Full> {
    // CR 120.8: "If a source would deal 0 damage, it does not deal damage at all."
    // Only damage left after prevention reaches this point, including infect.
    if game.table.can(Capability::PermanentDamaged) && !game.state.was_damaged(slot) {
        (game.state).remember(slot, Memo::Damaged)?;
    }
    // A creature that fights or bites deals damage as the effect of a spell or ability, which is
    // not combat damage (see CR 120.2b).
    if !combat
        && game.table.can(Capability::NoncombatDamaged)
        && !game.state.was_dealt_noncombat_damage(slot)
    {
        (game.state).remember(slot, Memo::NoncombatDamaged)?;
    }
    if combat && game.table.can(Capability::CombatDamagedCreature) {
        note_damaged_creature(game.state, source, slot)?;
    }
    if game.table.can(Capability::DamagedAnotherCreature) {
        note_damaged_another_creature(game.state, source, slot)?;
    }
    if !stacked && game.table.can(Capability::ReadsDamageTaken) {
        game.state.remember_damage_taken(slot, amount)?;
    }
    if !stacked && game.table.can(Capability::DamageTakenFrom) {
        note_damage_taken_from(game.state, source, slot, amount)?;
    }
    if !stacked && game.table.can(Capability::AddsUpDamageFrom) {
        note_damage_from_others(game, source, slot, amount)?;
    }
    if !stacked {
        note_damager(game, source, slot)?;
    }
    Ok(())
}

/// Notes that `source` dealt the creature in `slot` as much of the damage marked on it as `amount`, for
/// a creature that asks what a single source dealt it ([`Capability::MarksDamageBySource`]). Each token
/// of a stack is a source of its own, so of theirs, `dealers`, only what one of them dealt is noted.
#[cold]
#[inline(never)]
pub(super) fn note_marked_by<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    slot: L::Slot,
    (amount, dealers): (L::Count, Dealers<L>),
    combat: bool,
) -> Result<(), Full> {
    let each = dealers.each(amount.to_u64()).min(amount.to_u64());
    if each == 0 || !s.derived(slot).types.contains(Types::CREATURE) {
        return Ok(());
    }
    let each = L::Count::try_from_u64(each).ok_or_else(Full::here)?;
    // The tokens of a stack deal combat damage together each time, and noncombat damage one by one.
    let one_by_one = !combat && s.is_current(source) && s.multiplicity(source.slot) > 1;
    s.note_marked_by(slot, source, each, one_by_one.then(|| dealers.tokens()))
}

/// Has the permanent in `slot`, dealt damage by `source`, remember which object that was and of
/// which kinds, as far as a card of the game asks.
#[inline]
pub(super) fn note_damager<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if game.table.can(Capability::ReadsDamagedBy) {
        note_damaged_by(game.state, game.table, source, slot)?;
    }
    if game.table.can(Capability::ReadsDamagedByKinds) {
        note_damaged_by_kinds(game.state, game.table, source, slot)?;
    }
    if (game.table).can_any(const { Capabilities::any_of(OF_THE_DEALER) }) {
        note_the_dealer(game.state, game.table, source, slot)?;
    }
    Ok(())
}

/// What asks which permanent dealt damage to which ([`note_the_dealer`]).
const OF_THE_DEALER: [Capability; 3] = [
    Capability::ReadsDamagedThisGame,
    Capability::ReadsDamagersOfThis,
    Capability::BansRegenerationByDamage,
];

/// Notes what a card of the game asks of `source` and the permanent in `slot`, which it dealt damage:
/// that a planeswalker was dealt it by this object this game
/// ([`vellum_card::Filter::DealtDamageByThis`]), that the permanent was dealt it by this one this turn
/// ([`vellum_card::Filter::DealtDamageToThisThisTurn`]), and that a creature can't be regenerated
/// because this object dealt it damage
/// ([`vellum_card::RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE`], see CR 701.19c). The first two are of
/// a source on the battlefield, and the last goes on once the source has left.
#[cold]
#[inline(never)]
fn note_the_dealer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    let Some(victim) = s.permanent_at(slot) else {
        return Ok(());
    };
    let types = s.derived(slot).types;
    if s.is_current(source) && s.object(source.slot).on_battlefield() {
        if t.can(Capability::ReadsDamagedThisGame) && types.contains(Types::PLANESWALKER) {
            s.remember_damaged_this_game(slot, source)?;
        }
        if t.can(Capability::ReadsDamagersOfThis) {
            s.note_damaged(source, victim.into())?;
        }
    }
    if t.can(Capability::BansRegenerationByDamage) && types.contains(Types::CREATURE) {
        s.ban_regeneration_after_damage(t, victim, source)?;
    }
    Ok(())
}

/// Has the permanent in `slot`, dealt damage by `source`, remember which of the kinds of source a
/// card asks about that was ([`vellum_card::Filter::DealtDamageByMatchingThisTurn`]). "A Spider"
/// is a permanent (see CR 109.2), so a card elsewhere is of no kind, and neither is a spell unless
/// the filter names spells ([`vellum_card::Filter::names_spells`]). A permanent that
/// left or phased out before its ability dealt the damage is what it last was (see CR 608.2h).
#[cold]
#[inline(never)]
fn note_damaged_by_kinds<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    s.note_met(t, slot, &|s, met, you| {
        let Met::DamagedBy(filter) = met else {
            return false;
        };
        if s.is_current(source) && !s.object(source.slot).is_phased_out() {
            let source_of_kind = s.object(source.slot).on_battlefield()
                || (filter.names_spells() && s.object(source.slot).zone() == Zone::Stack);
            return source_of_kind && filter.matches(s, t, source.slot, you, &Words::NONE);
        }
        s.last_known(source).is_some_and(|row| {
            departed_matches(s, t, *filter, (source.slot, row), you, &Words::NONE)
        })
    })
}

/// Has the permanent in `slot`, dealt damage by `source`, remember it for the turn, for an
/// ability that triggers as "a creature dealt damage by this creature this turn dies"
/// ([`vellum_card::Filter::DealtDamageByThisThisTurn`]). A source that is no permanent now, or
/// that left and returned as a new object (see CR 400.7), has no such ability to trigger.
///
/// A delayed ability that asks what one creature dealt damage to
/// ([`vellum_card::Filter::DEALT_DAMAGE_BY_CARRIED`]) triggers whether or not that creature is
/// still there, so in a game with one the permanent also remembers a source that left before its
/// ability dealt the damage. It remembers a spell too, which the delayed ability it makes may
/// carry: "whenever a creature you control dealt damage this way dies this turn".
#[cold]
#[inline(never)]
fn note_damaged_by<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    let remembered = s.is_current(source) && s.object(source.slot).on_battlefield()
        || t.can(Capability::DamagedByCarried);
    if remembered {
        s.remember_damaged_by(slot, source)?;
    }
    Ok(())
}

/// Has `source` remember for the turn that it dealt combat damage to the permanent in `slot`, if
/// that is a creature as it is dealt the damage
/// ([`vellum_card::Condition::DealtCombatDamageToCreatureThisTurn`]). The source keeps the mark
/// itself, so what becomes of the creature later changes nothing, and a source that left and
/// returned is a new object with no mark (see CR 400.7).
#[cold]
#[inline(never)]
fn note_damaged_creature<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if s.is_current(source)
        && s.object(source.slot).on_battlefield()
        && s.derived(slot).types.contains(Types::CREATURE)
        && !s.combat_damaged_creature(source.slot)
    {
        s.remember(source.slot, Memo::CombatDamagedCreature)?;
    }
    Ok(())
}

/// Has `source` remember for the turn that it dealt damage to another creature in `slot`
/// ([`vellum_card::Condition::DamagedAnotherCreatureThisTurn`]). The source keeps the mark
/// itself, so what becomes of the damaged creature later changes nothing, and a source that left
/// and returned is a new object with no mark (see CR 400.7).
#[cold]
#[inline(never)]
fn note_damaged_another_creature<L: Layout>(
    s: &mut State<L>,
    source: ObjectRef<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if s.is_current(source)
        && s.object(source.slot).on_battlefield()
        && source.slot != slot
        && s.derived(slot).types.contains(Types::CREATURE)
        && !s.damaged_another_creature(source.slot)
    {
        s.remember(source.slot, Memo::DamagedAnotherCreature)?;
    }
    Ok(())
}
