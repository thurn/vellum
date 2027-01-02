//! The interpreter: what an ability's [`Behavior`] does to a game.
//!
//! A [`Behavior::Custom`] is a Rust body, called with the game and the resolution. A
//! [`Behavior::Data`] is effect data: [`run`] carries out its instructions with the
//! library's functions, and [`scene`] reads its expressions. The data is the same for every
//! layout; only the interpreter is compiled for each.
//!
//! Implements: CR 101.4, CR 608.2c

mod after_mana;
use after_mana::{add_choice, chosen_mana};
pub(crate) use after_mana::{after_added_mana, after_mana, mana_is_stopped, run_effect_mana};
mod apart;
pub(crate) mod bring;
pub(crate) mod catalog;
pub mod choices;
mod choose;
mod each_color;
pub(crate) mod entering;
mod fight;
mod guess_or_pile;
mod instead;
pub(crate) mod keyword;
mod mana_for_chosen;
pub(crate) use mana_for_chosen::{ManaGiven, mana_for_chosen};
mod may;
mod modal;
pub(crate) mod named;
mod one_of;
mod outside_resolution;
use outside_resolution::{of_player, with_registers};
mod own_amount;
mod repeat;
mod run;
mod scene;
mod widths;

use vellum_card::ManaGain;
use vellum_card::{Effect, Players};

use crate::bodies::Bodies;
use crate::card::{Ability, Behavior, Flow, ManaColor, Stop, Words};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Sink};
use crate::resolution::Resolution;
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

pub(crate) use apart::{instead_of_drawing, resolve_apart};
pub(crate) use guess_or_pile::note_guess_or_pile;
pub(crate) use keyword::{end_next_spell_payment_grants, protect_next_spell};
pub(crate) use may::agrees;
pub(crate) use outside_resolution::{
    ability_of, amount_aimed, amount_for, amount_for_chosen, amount_of_trigger, amount_through,
    condition_holds, condition_holds_for, condition_holds_through, for_cast, holds, holds_about,
    holds_for, holds_for_activator, holds_for_source, holds_through, names_nothing, objects_for,
    players_for, players_named, static_condition_holds, static_condition_holds_against, subject_of,
    types_among_for, without_resolution,
};
pub(crate) use own_amount::{amount_for_entry, amount_for_x, amount_of_source, without_a_scene};
pub use run::Run;
pub(crate) use run::no_primitive;
pub(crate) use scene::DieGroup;
pub(crate) use scene::Scene;
pub(crate) use scene::dealt_damage_with_types;
pub(crate) use scene::distinct;
pub(crate) use scene::returned_mana_value;
pub(crate) use scene::static_players_against;
pub(crate) use scene::{Outcome, Putter};
pub(crate) use widths::{counted_amount_for, counted_amount_through, mana_product_amount};

/// Resolves the ability `resolution` is of
/// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
/// spell or ability follows its instructions in the order written."
///
/// Until it ends, the sink names the spell that causes what happens
/// ([`Sink::resolving_spell`](crate::replacement::event::Sink::resolving_spell)) and who controls the
/// spell or ability ([`Sink::resolving_for`](crate::replacement::event::Sink::resolving_for)), and a
/// shield against what a spell or ability that targets its permanent does applies if this one does
/// ([`State::wake_targeting_shields`]).
#[inline]
pub fn resolve<'a, L: Layout>(game: &mut Game<'a, L>, resolution: &mut Resolution<'a, L>) -> Flow {
    let spell = resolution.entry.spell();
    let outer = std::mem::replace(&mut game.sink.resolving_spell, spell);
    let outer_for = (game.sink.resolving_for).replace(resolution.entry.controller());
    let shielded = (game.table.can(crate::table::Capability::ShieldsReadTargets)).then(|| {
        let targets = &resolution.entry.targets;
        (game.state).wake_targeting_shields(&|object| {
            (targets.as_slice().iter()).any(|target| target.as_object() == Some(object))
        })
    });
    let flow = if let Some(spell) = spell
        && crate::casting::splice::has_spliced(game.state, game.table, spell.slot)
    {
        crate::casting::splice::resolve(game, resolution, &mut resolve_own)
    } else {
        resolve_own(game, resolution)
    };
    game.sink.resolving_spell = outer;
    game.sink.resolving_for = outer_for;
    if let Some(shielded) = shielded {
        game.state
            .wake_targeting_shields(&|object| shielded.contains(&object));
    }
    flow
}

/// Carries out the resolving spell's or ability's own text: [`resolve`] without the cards
/// spliced onto a spell, or the text of one of them.
pub(crate) fn resolve_own<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
) -> Flow {
    if game.table.can(crate::table::Capability::ModalSpells)
        && let Some(modes) = resolution.ability.modes()
    {
        return modal::resolve(game, resolution, modes, &mut |run, effect| {
            run.carry_out(effect)
        });
    }
    match resolution.ability.body() {
        Behavior::Custom(custom) => {
            let bodies = custom.get::<Bodies>().expect("a body made by custom_body");
            bodies.of::<L>()(game, resolution)
        }
        Behavior::Data(effect) => data(game, resolution, effect),
    }
}

/// Gives `carry` each instruction of the resolving spell's or ability's own text in order, those of
/// its chosen modes alone, in place of carrying them out ([`resolve_own`]). A Rust body has no
/// instructions to give.
fn follow_own<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    carry: modal::Carry<'_, 'a, L>,
) -> Flow {
    if let Some(modes) = resolution.ability.modes() {
        return modal::resolve(game, resolution, modes, carry);
    }
    match resolution.ability.body() {
        Behavior::Custom(_) => Ok(()),
        Behavior::Data(effect) => carry(&mut Run::new(game, resolution), effect),
    }
}

/// Carries out an ability written as data. Out of line: most of what resolves in a game is
/// a permanent spell, which has no ability to run, or a mana ability, which
/// [`mana_ability`] does without coming here.
#[inline(never)]
fn data<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    effect: &'static Effect,
) -> Flow {
    Run::new(game, resolution).carry_out(effect)
}

/// Ends a resolution that came to `flow`, with a layer refresh for what follows. Returns
/// whether it paused at a question, or [`Full`] if a capacity ran out: the one place a
/// resolution's `Full` becomes the engine's (the crate's contract, "How a resolution stops").
#[inline]
pub fn finish<L: Layout>(game: &mut Game<'_, L>, flow: Flow) -> Result<bool, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    match flow {
        Ok(()) | Err(Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame) => Ok(false),
        Err(Stop::Pause) => Ok(true),
        Err(Stop::Full(full)) => Err(full),
    }
}

/// Carries out a mana ability whose costs are paid, making mana of the kind `color` its
/// activator chose (see [CR 605.3b](https://yawgatog.com/resources/magic-rules/#R6053b)): "An
/// activated mana ability doesn't go on the stack, so it can't be targeted, countered, or
/// otherwise responded to. Rather, it resolves immediately after it is activated."
///
/// One whose whole effect is to add mana, as a land's is, needs none of what resolving an
/// ability sets up, so it is done here directly: the mana solver taps for these in every
/// payment. `activation` describes the ability for any other.
///
/// What it does is the effect of an ability of its source, where its costs were its
/// controller's doing ([`Cause::Object`](crate::replacement::event::Cause::Object)). The mana added
/// directly is tagged so as it is noted, which opens no scope.
#[inline]
pub(crate) fn mana_ability<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: impl FnOnce() -> PendingTrigger<L>,
    ability: &'static Ability,
    color: ManaColor,
    words: Option<Words>,
) -> Result<(), Full> {
    crate::coverage::hit(ability);
    if let Some(mana) = chosen_mana(ability) {
        return add_choice(s, t, sink, &activation(), mana, color);
    }
    let activation = activation();
    crate::mana::note_counted(s, t, &activation, ability)?;
    // A mana ability has no targets (see CR 605.1a). Its body may ask a choice.
    resolve_mana(s, t, sink, activation, ability, words, Some(color), resolve)
}

/// Resolves a mana ability, whose instructions `carry_out` follows.
#[allow(clippy::too_many_arguments)]
fn resolve_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    words: Option<Words>,
    color: Option<ManaColor>,
    carry_out: impl for<'a> FnOnce(&mut Game<'a, L>, &mut Resolution<'a, L>) -> Flow,
) -> Result<(), Full> {
    let mut resolution = Resolution::of_trigger(&activation, ability);
    if let Some(color) = color {
        resolution.mana = color;
    }
    resolution.direct_words = words;
    if let Some(source) = activation.of.source {
        sink.enter_source(|| source);
    }
    // What it does is no part of the event it interrupts, such as the payment of a cost.
    let outer = event::interrupt(s, t);
    // Nor of a spell that resolves meanwhile, whose controller pays with it.
    let spell = sink.resolving_spell.take();
    let outer_for = sink.resolving_for.replace(activation.of.controller.seat());
    let mut game = Game::new(s, t, sink);
    let flow = carry_out(&mut game, &mut resolution);
    let done = if let Some(question) = resolution.question.take() {
        // An answer is needed by the enclosing transaction, which shares the sink's record
        // with this ability. Unwind back to it the same way a replacement choice does.
        Err(game.sink.asking.stop(question))
    } else {
        finish(&mut game, flow).map(|_| ())
    };
    sink.resolving_spell = spell;
    sink.resolving_for = outer_for;
    event::resume(s, outer);
    if activation.of.source.is_some() {
        sink.leave();
    }
    done
}

/// Carries out the action of an ability that acts from an opening hand
/// ([`vellum_card::Ability::opening_hand`]), as a mana ability is carried out: with no stack
/// entry, the card in its owner's hand as its source and that player as its controller. A
/// question its body asks stops the enclosing run of the step's actions, which shares the
/// sink's record of answers (`turn::paused_step`). One used any time its player could mulligan
/// asks nothing. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(crate) fn opening_hand_action<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: &PendingTrigger<L>,
    ability: &'static Ability,
) -> Result<(), Full> {
    crate::coverage::hit(ability);
    let mut resolution = Resolution::of_trigger(activation, ability);
    let source = activation.of.source;
    if let Some(source) = source {
        sink.enter_source(|| source);
    }
    let mut game = Game::new(s, t, sink);
    let flow = resolve(&mut game, &mut resolution);
    let done = match resolution.question.take() {
        Some(question) => Err(game.sink.asking.stop(question)),
        None => finish(&mut game, flow).map(|_| ()),
    };
    if source.is_some() {
        sink.leave();
    }
    done
}

/// [`mana_ability`] with a multiplier from [`vellum_card::ManaChange::Multiplies`] (`multiplier > 1`).
/// Out of line: only called when a multiplier replacement effect applies to this tap.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn mana_ability_multiplied<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: impl FnOnce() -> PendingTrigger<L>,
    ability: &'static Ability,
    color: ManaColor,
    multiplier: u64,
    words: Option<Words>,
) -> Result<(), Full> {
    use vellum_kernel::{Number as _, UnsignedNumber as _};

    crate::coverage::hit(ability);
    if let Some(mana) = chosen_mana(ability) {
        debug_assert!(mana.includes(color));
        let amount = u64::from(mana.amount)
            .checked_mul(multiplier)
            .ok_or(Full::here())?;
        let amount = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
        let activation = activation();
        let (player, source) = (activation.of.controller.seat(), activation.of.source);
        let added = s.add_mana(player, source, color, amount)?;
        sink.note_from(source, added);
        crate::mana::mark(s, t, player, source, color, amount)?;
        return layers::refresh(s, t, sink);
    }
    if let Behavior::Data(
        Effect::Mana(ManaGain::Product {
            player: Players::You,
        })
        | Effect::Sequence([Effect::Mana(ManaGain::Product { .. }), ..]),
    ) = ability.body()
    {
        let activation = activation();
        let (player, source) = (activation.of.controller.seat(), activation.of.source);
        let slot = source.filter(|&r| s.is_current(r)).map(|r| r.slot);
        for term in ability.product() {
            // Devotion to the color chosen alone, not to all five. That color is no word of the text.
            let (amount_read, words) = if term.kinds == vellum_card::Kinds::DevotionColor {
                let devotion = vellum_card::Amount::Devotion {
                    players: Players::You,
                    colors: vellum_card::Colors(1 << color.index()),
                };
                (devotion, None)
            } else {
                (term.amount, words)
            };
            let amount = if let vellum_card::Kinds::LastNotedOf(color) = term.kinds {
                slot.map_or(0, |slot| s.noted_mana_of(slot, color))
            } else if let vellum_card::Amount::Fixed(n) = term.amount {
                u64::from(n)
            } else if let Some(sl) = slot {
                counted_amount_through(s, t, sl, amount_read, words.unwrap_or_default())?.to_u64()
            } else {
                0
            };
            if amount == 0 {
                continue;
            }
            let scaled = amount.checked_mul(multiplier).ok_or(Full::here())?;
            let scaled = L::Mana::try_from_u64(scaled).ok_or(Full::here())?;
            let kind = match term.kinds {
                vellum_card::Kinds::Fixed(bits) if bits.is_power_of_two() => {
                    ManaColor::ALL[bits.trailing_zeros() as usize]
                }
                vellum_card::Kinds::Fixed(_)
                | vellum_card::Kinds::CouldProduce(_)
                | vellum_card::Kinds::ColorsCouldProduce(_)
                | vellum_card::Kinds::ColorsOfExiledWithThis
                | vellum_card::Kinds::ColorsOfThis
                | vellum_card::Kinds::DeckColors
                | vellum_card::Kinds::PaidCouldProduce
                | vellum_card::Kinds::CommanderIdentity
                | vellum_card::Kinds::ColorsNotedInDraft(_)
                | vellum_card::Kinds::ColorsOfMatchingInGraveyard(_)
                | vellum_card::Kinds::ColorsAmong(_)
                | vellum_card::Kinds::DevotionColor
                | vellum_card::Kinds::DifferentColors => color,
                vellum_card::Kinds::LastNotedOf(color) | vellum_card::Kinds::Optional(color) => {
                    color
                }
                vellum_card::Kinds::IfControlsColor(color) => {
                    let controller = s.controller(slot.ok_or(Full::here())?);
                    let words = vellum_card::Words::NONE;
                    let bits = crate::mana::colors_you_control(s, t, controller, &words);
                    if bits & (1 << color.index()) == 0 {
                        continue;
                    }
                    color
                }
                vellum_card::Kinds::IfExiledWithThis(color) => {
                    let linked = source.map_or(0, |source| {
                        crate::objects::linked::exiled_colors(s, t, source)
                    });
                    if linked & (1 << color.index()) == 0 {
                        continue;
                    }
                    color
                }
                vellum_card::Kinds::Chosen => {
                    let Some(chosen) = slot.and_then(|sl| crate::mana::chosen_color(s, sl)) else {
                        continue;
                    };
                    chosen
                }
                vellum_card::Kinds::LastNoted => {
                    let Some(noted) = slot.and_then(|sl| crate::mana::noted_type(s, sl, color))
                    else {
                        continue;
                    };
                    noted
                }
            };
            let added = s.add_mana(player, source, kind, scaled)?;
            sink.note_from(source, added);
            crate::mana::mark(s, t, player, source, kind, scaled)?;
        }
        return after_mana(s, t, sink, activation, ability, Some(color), words);
    }
    let activation = activation();
    let (player, source) = (activation.of.controller.seat(), activation.of.source);
    let extra = u64::from(ability.produces().amount)
        .checked_mul(multiplier - 1)
        .ok_or(Full::here())?;
    let extra = L::Mana::try_from_u64(extra).ok_or(Full::here())?;
    mana_ability(s, t, sink, || activation, ability, color, words)?;
    if !extra.is_zero() {
        let added = s.add_mana(player, source, color, extra)?;
        sink.note_from(source, added);
        crate::mana::mark(s, t, player, source, color, extra)?;
    }
    Ok(())
}
