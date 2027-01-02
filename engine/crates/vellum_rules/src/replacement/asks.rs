//! Whether a run, a turn's start, a step or a resolution may have to stop and ask a player about
//! a replacement effect.
//!
//! Implements: none. It reads what the modules that apply replacement effects may ask.

use super::run_asks::{dredge_may_ask, dredge_may_ask_in_step, exile_may_ask};
use super::run_asks::{miracle_may_ask, miracle_may_ask_in_step};
use super::{entering, event};
use crate::card::Ability;
use crate::layout::{Layout, Queue as _};
use vellum_kernel::event::Replaces;

use crate::replacement::event::{ReplacementKind, Sink};
use crate::state::{StackEntry, State};
use crate::table::{Capability, GameTable};

/// Whether a replacement effect's choice can come up ([CR 616.1]): an optional replacement
/// may apply during the next resolution or step, a replacement of draws whose instructions
/// may ask a question, or two replacements of damage whose order changes the result. The
/// engine runs each resolution and step that may meet such a choice on a copy of the state,
/// so the choice can pause it ([`crate::asking`]). A run that does not run
/// on the copy cannot pause, and takes the first candidate of any choice it meets ([`answer`]),
/// which declines an optional replacement.
///
/// This is the game-wide answer, which the engine reads before a step ends. Which step or
/// resolution may really ask is narrower for a card with miracle or dredge, which asks only as
/// a card is drawn ([`step_may_ask`], [`resolution_may_ask`]).
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
///
/// A commander's owner may put it into the command zone instead of a hand or library
/// (`zones::command`), so every run of a game with commanders may ask
/// ([`commanders_may_ask`]).
#[inline]
pub(crate) fn may_ask<L: Layout>(t: &GameTable) -> bool {
    t.can_either(Capability::Miracle, Capability::Dredge)
        || may_ask_in_any_run(t)
        || commanders_may_ask::<L>(t)
        || crate::combat::blocks::random_piles::possible(t)
        || t.replaces_any().replaces(ReplacementKind::BeginStep)
}

/// Whether the game has commanders, any of which may be put into a hand or library during a
/// run, where its owner may choose the command zone instead (see CR 903.9b), or an Attraction deck,
/// a card of which may have another replacement to choose from (see CR 718.6). False without a
/// test in a layout that keeps no command zone, which no game with commanders is dealt in.
#[inline]
fn commanders_may_ask<L: Layout>(t: &GameTable) -> bool {
    State::<L>::KEEPS_COMMAND_ZONE && (t.has_commanders() || t.has_attractions())
}

/// [`may_ask`] for every cause but miracle and dredge, each of which can come up in any run.
///
/// A player may choose a source to replace a loss, order draw replacements, ignore a coin or a die, pay to change a die's result, or
/// choose new targets for an extra copy of a spell.
/// A replacement can enter during the run, so check the table. A card whose
/// static ability replaces damage, token creation, counters, life gain or loss,
/// or a zone change (as a madness that another card gives does) can also give the
/// affected player a choice when the order changes the result (see CR 616.1). A
/// game without any of these pays one AND.
#[inline]
fn may_ask_in_any_run(t: &GameTable) -> bool {
    asks_about(t.replaces_any())
}

/// [`may_ask_in_any_run`] for one run, from the state `s` it starts in. Some replacements work only
/// from the battlefield ([`GameTable::replaces_only_in_play`]), as Glacial Chasm's of damage does.
/// Such a card in a library makes no run wait: its kinds count only while a permanent has them or
/// while the run may put a permanent onto the battlefield, as `enters` says, or one may return or
/// phase in. The choice needs two effects that apply to one event, so a permanent that comes by such
/// an ability during its run in another way, as by becoming a copy, would also have to meet another
/// replacement before that run ends. That choice takes its first candidate ([`answer`]).
#[inline]
fn may_ask_in_run<L: Layout>(s: &State<L>, t: &GameTable, enters: impl FnOnce() -> bool) -> bool {
    may_ask_in_any_run(t)
        && (asks_about(t.replaces_any().without(t.replaces_only_in_play()))
            || s.replacing().is_none_or(asks_about)
            || !(s.exiled_until_any() | s.phased_out()).is_empty()
            || enters())
}

/// Whether a player may choose how one of the events that `replaces` replaces is replaced.
#[inline]
fn asks_about(replaces: Replaces) -> bool {
    replaces.replaces_any([
        ReplacementKind::DrawInstructions,
        ReplacementKind::Damage,
        ReplacementKind::Tokens,
        ReplacementKind::Counters,
        ReplacementKind::LifeGainPlus,
        ReplacementKind::LethalLifeLoss,
        ReplacementKind::RadiationLoss,
        ReplacementKind::LosingGame,
        ReplacementKind::MoveChoice,
        ReplacementKind::Countering,
        ReplacementKind::CoinChoice,
        ReplacementKind::MillTimes,
        ReplacementKind::CopySpell,
        ReplacementKind::DieChoice,
    ])
}

/// Whether day or night turning a permanent over may ask what it does as it transforms, as a
/// turn begins or as an effect says it becomes night (see CR 702.145c): a game with daybound and
/// with a card that acts as it transforms. Also a game in which a player may skip a step and a rule
/// skips others: where the upkeep is skipped, the draw step is about to begin in the same run as the
/// turn does, since nobody gets priority in between.
#[inline]
pub(crate) fn turn_start_may_ask(t: &GameTable) -> bool {
    t.can(Capability::DayNight) && t.can(Capability::ActsAsTransforms)
        || t.replaces_any().replaces(ReplacementKind::BeginStep)
            && !t.rules_of(crate::state::RuleKind::SkipStep).is_empty()
}

/// Whether the turn-based actions of the step that has just begun in `s` may meet a
/// replacement effect's choice ([`may_ask`]). `sink` is the sink they will run with.
///
/// A card with miracle asks only as it is drawn ([`crate::keywords::miracle::as_drawn`]), and
/// the only turn-based action that draws is the draw step's (see CR 504.1: "First, the active
/// player draws a card."). That draw asks only when the card on top of the active player's
/// library has miracle and is the first card they draw this turn
/// ([`crate::keywords::miracle::may_ask_on_next_draw`]). A replacement of draws whose
/// instructions may draw another card ([`ReplacementKind::DrawInstructions`]) makes every step
/// run on the copy already, and one that has a player win or lose instead draws no card. While
/// a replacement may change how many cards are drawn, or a replay of a save may bind another
/// card to the slot drawn, any draw step may ask. The untap step may ask too, because the engine begins the steps after it in the
/// same run when no player receives priority there (see CR 502.4). A card with dredge asks
/// only as a player draws too ([`dredge_may_ask_in_step`]). A combat damage step may ask
/// whether a blocked creature assigns its damage as though it weren't blocked, in a game with
/// a card that says so ([`crate::combat::damage_may_ask`]), or what a creature turned face up as it
/// assigns or is dealt that damage chooses ([`crate::objects::face_down::use_may_ask`]). A declare blockers step may ask for the
/// piles that replace the declaration ([`crate::combat::blocks::random_piles`]). Any step may ask which
/// damage a shield or a redirection of a limited amount applies to while one is in force
/// ([`State::limits_next_damage`]). Every other step of a game whose
/// only such cards have miracle or dredge runs on the state itself, as in a game with none.
#[inline]
pub(crate) fn step_may_ask<L: Layout>(s: &State<L>, t: &GameTable, sink: &Sink<L>) -> bool {
    may_ask_in_run(s, t, || false)
        || s.limits_next_damage()
        || commanders_may_ask::<L>(t)
        || (t.can(Capability::Miracle) && miracle_may_ask_in_step(s, t, sink))
        || (t.can(Capability::Dredge) && dredge_may_ask_in_step(s, t, sink))
        || ((crate::combat::damage_may_ask(t) || crate::objects::face_down::use_may_ask(s, t))
            && matches!(
                s.turn().step(),
                crate::state::TurnStep::FirstStrikeDamage | crate::state::TurnStep::CombatDamage
            ))
        || (crate::combat::blocks::random_piles::possible(t)
            && s.turn().step() == crate::state::TurnStep::DeclareBlockers)
}

/// Whether the resolution of `entry` may meet a choice it did not declare it asks: a
/// replacement effect's ([`may_ask`]; for a card with miracle, [`miracle_may_ask`]), a mana ability's choice while a spell is being cast in
/// the resolution ([`Capability::ManaAbilityChoices`]), or a choice a permanent makes as it
/// enters. Manual payment may also choose the order of mana replacements. Automatic payment
/// uses an outcome it already selected while planning the payment.
///
/// A permanent makes such a choice only through a replacement effect of its own entering,
/// "As this enters", "enter as a copy" or "If this would enter, you may [pay a cost]
/// instead" (see CR 614.12: "Such effects may come from the
/// permanent itself if they affect only that permanent"), or as an Aura that enters other
/// than by resolving as an Aura spell (see CR 303.4f: "If an Aura is entering the battlefield
/// under a player's control by any means other than by resolving as an Aura spell, ... that
/// player chooses what it will enchant"). So in a game with such a card
/// ([`Capability::ChoosesAsEnters`]), a spell or ability whose body, `ability`, may put a
/// permanent onto the battlefield may ask, any resolution may while a card that makes such a
/// choice is exiled until a permanent leaves the battlefield, since it may be what makes that
/// permanent leave ([`event::return_may_ask`]), and a permanent spell (`ability` is `None`) may ask
/// only when its own face makes such a choice ([`Capability::ChoosesAsSpellResolves`],
/// [`enters_choosing`]), or while an effect has the next permanents enter as copies of another card,
/// which may ask ([`entering::enters_as_named_copy`]). Every other resolution runs on the state itself, as in a game with no
/// such card. A permanent with both a shield counter and a regeneration shield that an effect
/// would destroy asks its controller which replacement applies ([`destruction`]), so in a game
/// with shield counters ([`Capability::CounterReplacements`]) a resolution may ask while a
/// regeneration shield is on any permanent. A shield made earlier in the same resolution is
/// met with the first candidate. In a game with umbra armor, or another
/// effect of an Aura that replaces a destruction, every resolution may ask which of
/// several effects saves a permanent. In a game with a card that grants an entering choice
/// ([`Capability::GrantsEntryChoice`]), any permanent or token may ask as it enters, so every
/// resolution may. A battle whose controller has several opponents asks which of them protects
/// it as it enters ([`Capability::Battles`]). An instruction to transform may ask what a permanent
/// chooses as it transforms (see CR 701.27i, [`Capability::ActsAsTransforms`]), and one to attach a
/// permanent or put one onto the battlefield what it chooses as it becomes attached ([`Capability::ActsAsAttached`]). A spell to be
/// plotted as it resolves may ask whether that or its buyback, its rebound or its Adventure
/// says where it goes ([`State::plots_as_resolves`]). A spell whose buyback was paid may ask
/// whether that or another replacement of its move applies ([`crate::casting::buyback_paid`]). A permanent turned face up may ask what it
/// chooses as it turns ([`crate::objects::face_down::turning_up_may_ask`]). While a shield or a
/// redirection of a limited amount is in force ([`State::limits_next_damage`]), any resolution may ask
/// which of the damage it deals at one time that applies to. A game with none of them pays the ANDs
/// [`may_ask`] does and twelve more.
#[inline]
pub(crate) fn resolution_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: Option<&Ability>,
) -> bool {
    may_ask_in_run(s, t, || ability.is_none_or(Ability::may_enter_permanent))
        || s.limits_next_damage()
        || commanders_may_ask::<L>(t)
        || (t.can(Capability::Miracle) && miracle_may_ask(s, t, entry, ability))
        || (t.can(Capability::Dredge) && dredge_may_ask(ability))
        || (t.can(Capability::RemembersCast)
            && (exile_may_ask(s, entry)
                || crate::casting::buyback_paid(t, entry)
                || crate::casting::rebound_may_ask(s, t, entry)))
        || (t.can(Capability::Splice) && crate::casting::splice::text_may_ask(s, t, entry))
        || (t.can_either(
            Capability::ManaAbilityChoices,
            Capability::ManaReplacementOrder,
        ) && (t.can(Capability::ManaAbilityChoices)
            || s.profile().payment == crate::profile::Payment::Manual))
        || (t.can(Capability::ChoosesAsEnters)
            && (ability.is_some_and(|a| {
                a.may_enter_permanent() && body_may_enter_choosing(s, t, entry, a)
            }) || event::return_may_ask(s, t, s.exiled_until_any())
                || entering::enters_as_named_copy(s, t)))
        || (t.can(Capability::ChoosesAsSpellResolves)
            && (ability.is_none() || entry.spell().is_some())
            && enters_choosing(s, t, entry))
        || (t.can(Capability::Battles)
            && crate::combat::battles::protector_may_ask(s, t, entry, ability))
        || (t.can(Capability::CounterReplacements) && s.has_regeneration_shields())
        || t.can(Capability::ReplacesDestruction)
        || t.can(Capability::GrantsEntryChoice)
        || turn_start_may_ask(t)
        || crate::objects::face_down::turning_up_may_ask(s, t)
        || (t.can(Capability::ActsAsAttached)
            && ability.is_some_and(|a| a.attaches() || a.may_enter_permanent()))
        || (t.can(Capability::ActsAsTransforms)
            && ability
                .is_some_and(|a| (a.data_effects()).any(|e| e.any(&|e| e.turns_over().is_some()))))
}

/// Whether a printed face is an Aura or has an entering replacement that asks its controller.
#[inline]
pub(crate) fn face_enters_choosing_or_aura(face: &crate::card::Face) -> bool {
    face.subtypes
        .read(&crate::card::Words::NONE)
        .contains(crate::card::Subtype::Aura)
        || face.asks_as_enters()
}

/// Whether `ability`'s body (which [`Ability::may_enter_permanent`] said may put a permanent
/// onto the battlefield) can actually put a permanent that chooses as it enters or an Aura
/// onto the battlefield for this `entry`.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "checks printed faces of an entering permanent for entering replacements or Aura"
)]
fn body_may_enter_choosing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
) -> bool {
    let crate::card::Behavior::Data(effect) = ability.body() else {
        return true;
    };
    effect.any(&|e| {
        if !e.enters_itself() {
            return false;
        }
        if matches!(
            *e,
            crate::card::Effect::ReturnTransformed { under: None, .. }
                | crate::card::Effect::Keyword(vellum_card::KeywordEffect::ReturnConverted(_))
        ) && entry.targets.is_empty()
        {
            t.def(entry.card())
                .faces
                .iter()
                .any(face_enters_choosing_or_aura)
        } else if matches!(
            *e,
            crate::card::Effect::CreateCopies {
                of: crate::card::Objects::Target(_),
                ..
            }
        ) {
            entry.targets.iter().any(|target| {
                target
                    .as_object()
                    .is_some_and(|obj| face_enters_choosing_or_aura(s.copiable(obj.slot).face(t)))
            })
        } else {
            true
        }
    })
}

/// Whether the permanent spell of `entry` has a replacement effect of its own entering that
/// asks its controller: a value it chooses as it enters ([`vellum_card::Rewrite::Choose`]), a
/// permanent
/// it may enter as a copy of ([`vellum_card::Rewrite::EnterAsCopy`]), a cost it enters only if
/// they pay
/// ([`vellum_card::Rewrite::EntersUnless`]) or the chapter read ahead starts it on (see
/// CR 702.155b). Read from its copiable values, which
/// are what it enters with (see CR 614.12: "To determine which replacement effects apply and
/// how they apply, check the characteristics of the permanent as it would exist on the
/// battlefield"), as entering replacements are read (`entering`). An entry with no spell may ask.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a permanent spell has one printed face on the stack, the face it enters with"
)]
fn enters_choosing<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> bool {
    let Some(spell) = entry.spell() else {
        return true;
    };
    s.copiable(spell.slot).face(t).asks_as_enters()
}
