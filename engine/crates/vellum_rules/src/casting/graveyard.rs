//! Permissions from permanents to cast a spell from a graveyard once each turn
//! ([`vellum_card::Ability::cast_from_graveyard_each_turn`]), as "Once during each of your
//! turns, you may cast a permanent spell with mana value 2 or less from your graveyard" says.
//!
//! A permission belongs to the permanent with the ability: a second such permanent gives a
//! second cast in the same turn, and a permanent that enters later in the turn is a new
//! object whose permission is unused. The spell is cast with the usual timing and costs. A
//! spell cast from the graveyard under another permission, such as flashback or escape,
//! uses none of these.
//!
//! A rule change may also let a player cast such spells as often as they can pay
//! ([`vellum_card::Governed::CastFromGraveyard`]), for life beside their other costs or for nothing more. A
//! spell cast under one keeps [`CostChange::FromGraveyard`] while it is on the stack, which says
//! the life it costs and the counter its permanent enters with. One that asks for a cost paid with
//! objects makes a way of casting of its own ([`vellum_card::AddedGrant`]), so the parts are paid as those
//! of any other casting option are. So does a permanent's permission for each turn that asks for such
//! a cost ([`vellum_card::Ability::cast_from_graveyard_each_turn_paying`]), which the cast uses as it
//! begins ([`begin_added`]).
//!
//! A permanent's permission may instead say only "If a spell cast this way would be put into your
//! graveyard, exile it instead" ([`vellum_card::Ability::exiles_graveyard_cast`]). The cast uses it as
//! it begins too, and the spell is exiled whatever becomes of the permanent ([`use_marking`]).
//!
//! "You may cast a creature spell from your graveyard this turn." is such a rule change for one
//! spell ([`vellum_card::Governed::CastOnceFromGraveyard`]). Each effect that says it is an entry of the Effects
//! store, and the cast ends one of them ([`use_permission`]). What it says of the spell besides its
//! counter starts on the spell as it is cast and goes on with the permanent it becomes.
//!
//! A permanent's permission may also say "If you cast a spell this way, that artifact creature enters
//! with a finality counter on it" ([`vellum_card::Ability::cast_from_graveyard_each_turn_entering`]).
//! It is used as the cast begins in the same way, and the counter is noted on the spell. So is one whose
//! artifact "enters tapped" ([`vellum_card::Ability::cast_from_graveyard_each_turn_tapped`]), and one for
//! only some of the graveyard's cards, which must be asked before the card leaves the graveyard
//! ([`vellum_card::Ability::cast_from_graveyard_each_turn_among`]).
//!
//! Another permission is for a land and a spell of each permanent type each turn ([`each_type`]),
//! and another for either a land or a spell ([`shared`]), which may come from outside the game too
//! ([`outside`]). One more is for a land and for a spell from any graveyard ([`among_all`]).
//!
//! Implements: none. Finds the permissions a static ability gives for casting legality.

use vellum_card::{
    Ability, AddedBy, AddedGrant, Amount, Castings, CostPart, CounterKind, EachTurnSays, Face,
    FaceIx, Filter, GraveyardCasts, Modification, Objects, StatValue, Words,
};
use vellum_kernel::effects::{LayerChange, Resolved};
use vellum_kernel::reference::Spell;

use crate::card::ObjectAbility;
use crate::continuous::rule_change::{self, Spelled};
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::Sink;
use crate::state::{
    Continuous, CostChange, Duration, Memo, MoveReplacement, ObjectRef, RuleId, RuleKind,
    StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};

use super::steps::top;

mod among_all;
mod each_type;
pub(super) use each_type::{asks, choose, decision};
pub(super) mod keyed;
mod marked;
mod one_among;
pub(super) use marked::Under;
pub(super) use marked::to_cast_under;
use marked::use_marking;
pub(super) mod outside;
pub(super) mod own;
mod shared;
pub(super) use shared::{lands, play_land};
pub(super) mod theirs;
mod top_card;
pub(super) use top_card::collapsed;
mod which;
pub(crate) use which::{answer as answer_which, ask as ask_which, decision as which_decision};

/// The number of counters on the permanent in `slot` that `spells`, its permission's filter,
/// compares with, or 0 if it compares with none. The count is read as the card is cast (see
/// [CR 601.3]), so of the permanent as it is then.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
fn own_counters<L: Layout>(s: &State<L>, slot: L::Slot, spells: &Filter) -> u32 {
    if let Filter::Stat {
        value: StatValue::Amount(&Amount::Counters(Objects::This, kind)),
        ..
    } = *spells
    {
        u32::try_from(s.counters_of(slot, kind).to_u64()).unwrap_or(u32::MAX)
    } else if let Filter::All(parts) = *spells {
        parts
            .iter()
            .map(|part| own_counters(s, slot, part))
            .max()
            .unwrap_or(0)
    } else {
        0
    }
}

/// The ability of the permanent in `slot` whose unused permission lets its controller `player` cast
/// the card in `card` as the face beside it from their graveyard, with the last number as the value of
/// X, if it has one. Whose turn it is, the caller has asked.
#[inline]
fn accepting<'t, L: Layout>(
    s: &State<L>,
    t: &'t GameTable,
    player: Seat,
    slot: L::Slot,
    (card, face, x): (L::Slot, &Face, u8),
) -> Option<(ObjectAbility, &'t Ability)> {
    if s.controller(slot) != player || s.cast_from_graveyard_this_turn(slot) {
        return None;
    }
    s.abilities(t, slot).find(|&(index, ability)| {
        ability.graveyard_cast().is_some_and(|spells| {
            let words: Words = s.ability_words(t, slot, index);
            let counted = own_counters(s, slot, spells);
            crate::filter::matches_cast_face_counting(spells, face, player, &words, x, counted)
                && marked::may_take(s, t, player, card, ability, &words)
        })
    })
}

/// The permanent whose unused permission lets `player` cast the card in `card` as `face` from their
/// graveyard with `x` as the value of X, if one does: the first such permanent in battlefield order, and one
/// whose permission is for a spell alone and leaves it be before one that could let them play a
/// land instead ([`shared`]) or that says something of the spell ([`vellum_card::Ability::marks_graveyard_cast`]). None outside `player`'s own turn,
/// since each permission is for "each of your turns".
///
/// A permission for only some cards of the graveyard ([`EachTurnSays::Among`]) finds a card only while
/// it is there, so it must be used as the cast begins. It then comes before one that a larger X would
/// put the spell out of reach of, so that the caster may still announce any X, and before one that has
/// the permanent enter tapped or with a counter.
pub(super) fn permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
    face: &Face,
    x: u8,
) -> Option<L::Slot> {
    if s.turn().active() != player {
        return None;
    }
    let (mut for_more, mut among, mut one_among, mut limited) = (None, None, None, None);
    for &slot in s.battlefield() {
        match accepting(s, t, player, slot, (card, face, x)) {
            Some((index, ability))
                if ability.graveyard_play().is_none() && !ability.marks_graveyard_cast() =>
            {
                if !t.can(Capability::ReadsGraveyardArrivals)
                    || marked::whatever_x(s, t, player, face, (slot, index, ability))
                {
                    return Some(slot);
                }
                limited = limited.or(Some(slot));
            }
            // It could let them play a land instead, so one for a spell alone is used before it.
            Some((_, ability)) if ability.plays_one_among_graveyard().is_some() => {
                one_among = one_among.or(Some(slot));
            }
            Some((_, ability))
                if matches!(ability.graveyard_cast_says(), EachTurnSays::Among(_)) =>
            {
                among = among.or(Some(slot));
            }
            Some(_) => for_more = for_more.or(Some(slot)),
            None => {}
        }
    }
    let among = among.or(one_among);
    if among.is_none() && limited.is_some() {
        limited
    } else {
        among.or(for_more)
    }
}

/// The rule change in force for `player` that lets them cast `face` from a graveyard with `x`
/// as the value of X ([`vellum_card::Governed::graveyard_casts`]), if one does: the one that asks
/// for the least life beside the spell's other costs, which it is returned with, and among those
/// one that the cast doesn't use up. When `own_graveyard` is false, only rules that allow casting
/// from any graveyard qualify.
#[cold]
#[inline(never)]
pub(super) fn rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    x: u8,
    own_graveyard: bool,
) -> Option<(RuleId, u8)> {
    if t.rules_of(RuleKind::CastFromGraveyard).is_empty() {
        return None;
    }
    rule_change::permissions(s, t, player, RuleKind::CastFromGraveyard)
        .iter()
        .filter(|&id| {
            let cast = terms(t, id);
            !cast.pay_life
                && (own_graveyard || cast.any_graveyard)
                && theirs::reaches(s, t, player, id, slot)
                && t.rule(id).what.added_grant().is_none()
                && top_card::may_begin(s, player, slot, cast)
                && accepts(s, t, player, id, slot, face, x)
        })
        .map(|id| (id, life_of(t, id)))
        .min_by_key(|&(id, life)| {
            let t = terms(t, id);
            (life, t.once, t.exiled_instead)
        })
}

/// The permanent whose unused permission for one spell each turn at a cost gives `player` the way to
/// cast that `grant` describes ([`vellum_card::Ability::cast_from_graveyard_each_turn_paying`]): the
/// first such permanent in battlefield order. None outside `player`'s own turn.
#[cold]
#[inline(never)]
pub(super) fn paying_permitter<L: Layout>(
    s: &State<L>,
    player: Seat,
    t: &GameTable,
    grant: AddedGrant,
) -> Option<L::Slot> {
    if s.turn().active() != player {
        return None;
    }
    s.battlefield().iter().copied().find(|&slot| {
        s.controller(slot) == player
            && !s.cast_from_graveyard_this_turn(slot)
            && (s.abilities(t, slot)).any(|(_, ability)| {
                (ability.graveyard_cast_paying()).is_some_and(|terms| terms.grant() == grant)
            })
    })
}

/// Whether `player` may cast a card from their graveyard as `face` for a cost paid with objects beside
/// its other costs, as "by foraging in addition to paying their other costs" does
/// ([`AddedGrant`]). Nothing in such a permission's filter turns on X.
#[cold]
#[inline(never)]
fn paid_with_objects<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> bool {
    (t.keyed_grants().added()).any(|(_, grant, _)| {
        rule_change::accepts(grant.spells, face, 0)
            && match grant.by {
                AddedBy::GraveyardRule => {
                    (rule_change::permissions(s, t, player, RuleKind::CastFromGraveyard).iter())
                        .any(|id| t.rule(id).what.added_grant() == Some(grant))
                }
                AddedBy::EachTurn => paying_permitter(s, player, t, grant).is_some(),
                AddedBy::OwnAbility | AddedBy::LibraryTop | AddedBy::LinkedExile => false,
            }
    })
}

/// Begins what the permission says of `spell`, just put on the stack from `player`'s graveyard for the
/// cost numbered `way` among the game's ([`vellum_card::KeyedGrants::added`]): a permission for one
/// spell each turn is used from here on, since paying the cost may take the permanent that gave it
/// off the battlefield, and the spell is exiled where it would go to the graveyard if the permission
/// says so (see CR 614.1a).
#[cold]
#[inline(never)]
pub(super) fn begin_added<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    card: L::Card,
    way: u8,
) -> Result<(), Full> {
    let Some((grant, _)) = t.keyed_grants().added_at(way) else {
        return Ok(());
    };
    // The card shown where the controller chooses between this exile and another replacement.
    let mut exiler = card;
    if grant.by == AddedBy::EachTurn
        && let Some(permitter) = paying_permitter(s, player, t, grant)
    {
        #[cfg(debug_assertions)]
        if let Some((_, ability)) = (s.abilities(t, permitter))
            .find(|(_, ability)| ability.graveyard_cast_paying().is_some())
        {
            crate::coverage::hit(ability);
        }
        s.remember(permitter, Memo::CastFromGraveyard(None))?;
        exiler = s.definition(permitter).record(t).0;
    }
    if grant.exiled_instead {
        exile_afterwards(s, spell, exiler)?;
    }
    Ok(())
}

/// "If a spell cast this way would be put into your graveyard, exile it instead", of `spell` (see
/// [CR 614.1a]): "Effects that use the
/// word 'instead' are replacement effects." `source` is the card whose effect this is.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
fn exile_afterwards<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    source: L::Card,
) -> Result<(), Full> {
    let goes = Continuous::Move(spell.into(), MoveReplacement::ExileInsteadOfGraveyard);
    s.start_effect(source, goes, Duration::Indefinite)
}

/// The terms of the rule change `id`, which lets a player cast spells from their graveyard.
fn terms(t: &GameTable, id: RuleId) -> GraveyardCasts {
    (t.rule(id).what.graveyard_casts()).expect("a rule of kind CastFromGraveyard")
}

/// Whether the rule change `id`, of kind [`RuleKind::CastFromGraveyard`], lets the card in `slot` be
/// cast as `face` with `x` as the value of X.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    slot: L::Slot,
    face: &Face,
    x: u8,
) -> bool {
    super::card_stats::accepts(s, t, player, slot, terms(t, id).spells, face, x.into())
}

/// Whether a rule change in force lets `player` cast `face` of the card in `slot` from their
/// graveyard by paying life equal to its mana value rather than its mana cost
/// ([`vellum_card::Governed::CastFromGraveyardForLife`]).
pub(super) fn permits_for_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    if t.rules_of(RuleKind::CastFromGraveyard).is_empty()
        || !rule_change::plays_as_held(s, t, player, slot)
    {
        return false;
    }
    rule_change::permissions(s, t, player, RuleKind::CastFromGraveyard)
        .iter()
        .any(|id| terms(t, id).pay_life && accepts(s, t, player, id, slot, face, 0))
}

/// The life a spell cast as the rule change `id` allows costs beside its other costs.
fn life_of(t: &GameTable, id: RuleId) -> u8 {
    life_in(terms(t, id).parts.iter())
}

/// The life among `parts` of a cost.
fn life_in<'a>(parts: impl Iterator<Item = &'a CostPart>) -> u8 {
    parts
        .map(|part| if let CostPart::Life(n) = part { *n } else { 0 })
        .fold(0, u8::saturating_add)
}

/// Whether a permanent's permission for each turn lets `player` cast `face` from their graveyard
/// with `x` as the value of X: one for a spell ([`permitter`]), or one for a spell of each
/// permanent type ([`each_type::open_types`]). Of a card in a graveyard they don't play as their own, only
/// one for every graveyard ([`among_all`]).
fn by_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
    face: &Face,
    x: u8,
) -> bool {
    if among_all::is_foreign(s, t, player, card) {
        return t.can(Capability::MarksGraveyardCasts)
            && permitter(s, t, player, card, face, x).is_some();
    }
    permitter(s, t, player, card, face, x).is_some()
        || !each_type::open_types(s, t, player, face).is_empty()
}

/// Whether some permission of a permanent or rule change, used up or not by other casts, lets
/// `player` cast `face` of the card in `slot` from its graveyard with `x` as the value of X,
/// whatever it costs.
pub(super) fn allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    x: u8,
) -> bool {
    let own = rule_change::plays_as_held(s, t, player, slot);
    by_permanent(s, t, player, slot, face, x)
        || rule(s, t, player, slot, face, x, own).is_some()
        || permits_for_life(s, t, player, slot, face)
        || own && paid_with_objects(s, t, player, face)
}

/// The rule change that casting `face` of the card in `slot` from its graveyard relies on, if one
/// does: one that asks for no life and isn't used up, or any other where no permanent's permission
/// for each turn ([`by_permanent`]) accepts the spell. For a card in an opponent's graveyard, only
/// rules that allow casting from any graveyard qualify. The player would choose which permission
/// they use (see [CR 601.3]), and this takes the one that costs the least.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
pub(super) fn relied_on<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    x: u8,
) -> Option<(RuleId, u8)> {
    let own = rule_change::plays_as_held(s, t, player, slot);
    rule(s, t, player, slot, face, x, own).filter(|&(id, life)| {
        (life == 0 && !terms(t, id).once) || !by_permanent(s, t, player, slot, face, x)
    })
}

/// Whether a permission of a permanent or rule change lets `player` cast `face` of the card in
/// `slot` from its graveyard with `x` as the value of X, and asks for no life beside its costs.
pub(super) fn permits_as_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    x: u8,
) -> bool {
    relied_on(s, t, player, slot, face, x).map_or_else(
        || by_permanent(s, t, player, slot, face, x),
        |(_, life)| life == 0,
    )
}

/// Whether a permission of a permanent or rule change lets `player` cast `face` of the card in
/// `slot` from its graveyard for `costs`, with `x` as the least value of X, and they have the life
/// it asks for beside the life the spell's other costs take (see [CR 119.4]): "the player may do
/// so only if their life total is greater than or equal to the amount of the payment."
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
pub(super) fn permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    x: u8,
) -> bool {
    let Some((_, asked)) = relied_on(s, t, player, slot, face, x) else {
        return by_permanent(s, t, player, slot, face, x);
    };
    asked == 0 || {
        let parts = life_in(face.cost_parts(costs, t.keyed_grants()));
        // Its Phyrexian symbols may leave no way to pay but life (see CR 107.4f).
        let symbols = if face.cost.phyrexian() == 0 {
            0
        } else {
            let def = s.card_def(t, slot);
            let ix = def.and_then(|def| {
                (def.face_ixs())
                    .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))
            });
            let face = ix.unwrap_or(FaceIx::FRONT);
            super::legal::phyrexian_least_life(s, t, player, Opt::cast(slot, face, costs))
        };
        life::can_pay_to_cast(
            s,
            t,
            player,
            asked.saturating_add(parts).saturating_add(symbols),
        )
    }
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn rule_of_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> Option<RuleId> {
    let Opt::Cast { slot, how } = option else {
        unreachable!("a cast option");
    };
    let (face, costs) = how.parts();
    let face = s.copiable(slot).turned(t, face).face(t);
    let x = least_x(s, t, player, face, costs);
    relied_on(s, t, player, slot, face, x).map(|(rule, _)| rule)
}

/// The least X that `player` may announce as they cast `face` from a graveyard for its costs, past
/// the values an effect stops, or 0 where none is announced: the X a permission is asked of.
pub(super) fn least_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    costs: Castings,
) -> u8 {
    super::costs::x_range_start(face, costs, t.keyed_grants(), false).map_or(0, |least| {
        crate::continuous::rule_change::raised_least_x(s, t, player, face, least)
    })
}

/// Notes on `spell`, just put on the stack from a graveyard, the rule change it is cast under,
/// if it is cast under one, and starts what that says of it. `permitted` says that no way of its
/// own lets it be cast from there, so that without a rule change it is cast under a permanent's
/// permission, which may say something of it too ([`shared::begin`], [`use_marking`]).
///
/// Returns whether a permission is still to be used as the spell becomes cast ([`use_permission`]).
#[inline]
pub(super) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    card: L::Card,
    (under, permitted): (Under<L>, bool),
) -> Result<bool, Full> {
    let rule = match under {
        Under::Rule(rule) => rule,
        Under::Permanent(slot) => {
            if !use_marking(s, t, slot, spell, card)? {
                shared::use_at_once(s, t, player, slot, spell)?;
            }
            return Ok(false);
        }
        Under::EachType => return Ok(permitted),
        Under::Unsettled => {
            // Only a game where a permanent's permission is for a land too says anything else of the
            // spell.
            if permitted && t.changes_land_plays() {
                shared::begin(s, t, player, spell)?;
            }
            return Ok(permitted);
        }
    };
    let by = Continuous::Cost(spell, CostChange::FromGraveyard(rule));
    s.start_effect(card, by, Duration::Indefinite)?;
    let rule_terms = terms(t, rule);
    if rule_terms.exiled_instead {
        exile_afterwards(s, spell, card)?;
    }
    if !rule_terms.changed.is_empty() {
        change_spell(s, t, player, spell, rule, rule_terms.changed)?;
    }
    Ok(permitted)
}

/// Starts each of `changed` on `spell`, as "it ... is a Vampire in addition to its other types"
/// says of a spell cast by the rule change `rule`. It is so on the stack, and as the permanent the
/// spell becomes (see [CR 400.7a]): "Effects from spells, activated abilities, and triggered
/// abilities that change the characteristics or controller of a permanent spell on the stack
/// continue to apply to the permanent that spell becomes." The effect came from the ability that
/// gave the permission, so its source is that ability's card.
///
/// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
#[cold]
#[inline(never)]
fn change_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    rule: RuleId,
    changed: &'static [Modification],
) -> Result<(), Full> {
    let source = (s.rule_effect_source(player, rule)).expect("a permission in force");
    for &modification in changed {
        // The definition check holds these to added card types and subtypes, which read nothing.
        let change = LayerChange::resolve(modification, t, player, &Words::NONE, &|_| None)?;
        if let Resolved::Apply(change) = change {
            s.start_layer_on_spell(source, spell, change, Duration::Indefinite)?;
        }
    }
    Ok(())
}

/// Whether the spell `entry`, being cast from `player`'s graveyard under a permission, may be cast
/// with `x` as the value of X: under the rule change it is cast under, or else under a
/// permanent's permission for the turn.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn still_permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    x: u8,
) -> bool {
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return true;
    };
    let face = t.def(card).face(face);
    s.cast_from_graveyard_by(object).map_or_else(
        || {
            s.graveyard_type_of(object).is_some()
                || by_permanent(s, t, player, object.slot, face, x)
        },
        |id| accepts(s, t, player, id, object.slot, face, x),
    )
}

/// The life the spell `object` costs beside its other costs, as the rule change it is cast
/// under says ([`CostChange::FromGraveyard`]).
#[inline]
pub(super) fn life_owed<L: Layout>(s: &State<L>, t: &GameTable, object: ObjectRef<L>) -> u8 {
    if !t.can(Capability::CastsFromGraveyard) {
        return 0;
    }
    s.cast_from_graveyard_by(object)
        .map_or(0, |id| life_of(t, id))
}

/// The life that casting the card in `slot`, still in `player`'s graveyard, as its face `at` with
/// `costs` and `x` would owe beside its other costs once it is a spell ([`life_owed`]), so that
/// what is offered can be paid for with a land that takes life for its mana. None where the card
/// has another way to be cast from there, which uses no such rule change.
#[inline]
pub(super) fn life_to_begin<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    at: FaceIx,
    costs: Castings,
    x: u64,
) -> u8 {
    if !t.can(Capability::CastsFromGraveyard) || s.object(slot).zone() != Zone::Graveyard {
        return 0;
    }
    permission_to_begin(s, t, player, slot, at, costs, x).map_or(0, |(_, life)| life)
}

/// Adds to `spelled` what the permission that casting the card in `slot`, still in `player`'s
/// graveyard, relies on would say of the spell, as it says once the spell is on the stack
/// ([`change_spell`]).
#[cold]
#[inline(never)]
pub(crate) fn types_to_come<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    at: FaceIx,
    costs: Castings,
    spelled: &mut Spelled,
) {
    if !t.can(Capability::CastsFromGraveyard) || s.object(slot).zone() != Zone::Graveyard {
        return;
    }
    let Some((rule, _)) = permission_to_begin(s, t, player, slot, at, costs, 0) else {
        return;
    };
    for &modification in terms(t, rule).changed {
        match LayerChange::<L>::resolve(modification, t, player, &Words::NONE, &|_| None) {
            Ok(Resolved::Apply(LayerChange::AddTypes(types))) => {
                spelled.types = spelled.types.union(types);
            }
            Ok(Resolved::Apply(LayerChange::AddSubtype(subtype))) => {
                spelled.subtypes = spelled.subtypes.with(t.subtypes(), subtype);
            }
            // The definition check holds these to added card types and subtypes.
            _ => {}
        }
    }
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn permission_to_begin<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    at: FaceIx,
    costs: Castings,
    x: u64,
) -> Option<(RuleId, u8)> {
    if which::has_own_way(s, t, player, slot, at, costs) {
        return None;
    }
    let face = s.copiable(slot).turned(t, at).face(t);
    let x = u8::try_from(x).unwrap_or(u8::MAX);
    relied_on(s, t, player, slot, face, x)
}

/// The counter that the permanent the spell in `slot` becomes enters with, as the rule change it
/// was cast under says: "If you cast a spell this way, that artifact enters with a finality
/// counter on it." A copy of the spell was not cast (see [CR 707.10]), so it has none.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[cold]
#[inline(never)]
pub(crate) fn counter_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<CounterKind> {
    let id = s.cast_from_graveyard_by(s.object_ref(slot))?;
    terms(t, id).enters_with
}

/// The life `player` would pay beside its other costs to cast the card in `slot` from their
/// graveyard as a rule change allows, if it would be cast so and costs some: what the card shows
/// with its mana cost.
#[allow(
    clippy::disallowed_methods,
    reason = "the card shows the cost of its face up, the one the client draws"
)]
pub fn graveyard_life_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<u8> {
    if t.rules_of(RuleKind::CastFromGraveyard).is_empty()
        || s.object(slot).zone() != Zone::Graveyard
        || !rule_change::plays_as_held(s, t, player, slot)
    {
        return None;
    }
    let face = s.copiable(slot).face(t);
    let (_, life) = relied_on(s, t, player, slot, face, 0)?;
    (face.playable() && life > 0).then_some(life)
}

/// The cards in graveyards `player` may cast from while they have a rule change's permission to
/// cast from a graveyard, or while it is their turn and they control a permanent whose permission
/// is unused: the cards a priority decision looks at for casts under such a permission. Which
/// faces of them a permission accepts is checked as each is offered.
#[cold]
#[inline(never)]
pub(super) fn sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> crate::bitboard::Bitboard<L::Slot> {
    let rules = rule_change::permissions(s, t, player, RuleKind::CastFromGraveyard);
    if rules.iter().any(|id| terms(t, id).any_graveyard) || among_all::spell_open(s, t, player) {
        return among_all::every_graveyard(s);
    }
    let any_unused = s.turn().active() == player
        && s.battlefield().iter().any(|&slot| {
            s.controller(slot) == player
                && !s.cast_from_graveyard_this_turn(slot)
                && s.abilities(t, slot).any(|(_, ability)| {
                    ability.graveyard_cast().is_some() || ability.graveyard_cast_paying().is_some()
                })
        });
    if any_unused || each_type::any_open(s, t, player) || !rules.is_empty() {
        rule_change::graveyard_to_play(s, t, player)
    } else {
        crate::bitboard::Bitboard::EMPTY
    }
}

/// Uses the permission that the spell on top of the stack was cast from `player`'s graveyard
/// under, as it becomes cast: pays the life the rule change it is cast under asks for
/// ([`life_owed`]), the last of its costs, and ends that permission if it is for one spell, or uses
/// up the permission of the first permanent that accepts it.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn use_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    let entry = top(s);
    let x = entry.x.to_u8_saturating();
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return Ok(());
    };
    if let Some(rule) = s.cast_from_graveyard_by(object) {
        if terms(t, rule).once {
            theirs::use_up(s, t, player, rule, object);
        }
        let owed = life_owed(s, t, object);
        if owed > 0 {
            life::pay(&mut Game::new(s, t, sink), player, L::Life::from(owed))?;
        }
        return Ok(());
    }
    let face = t.def(card).face(face);
    if let Some(card_type) = s.graveyard_type_of(object) {
        return each_type::use_type(s, t, player, card_type);
    }
    if let Some(permitter) = permitter(s, t, player, object.slot, face, x) {
        // One that says something of the spell is used as the cast begins ([`begin`]), unless the least X
        // was one that another permission accepts and the X chosen is not.
        if t.can(Capability::MarksGraveyardCasts)
            && let Some(spell) = s.spell(object)
            && use_marking(s, t, permitter, spell, card)?
        {
            return Ok(());
        }
        shared::settle(s, t, permitter)?;
        // The permission did what it says: a spell was cast for it.
        #[cfg(debug_assertions)]
        if let Some((_, ability)) = s
            .abilities(t, permitter)
            .find(|(_, ability)| ability.graveyard_cast().is_some())
        {
            crate::coverage::hit(ability);
        }
        s.remember(permitter, Memo::CastFromGraveyard(None))?;
    } else if let Some(card_type) = each_type::first_open(s, t, player, face) {
        // An X too large for the permission the cast began under is one of its type.
        return each_type::use_type(s, t, player, card_type);
    }
    Ok(())
}
