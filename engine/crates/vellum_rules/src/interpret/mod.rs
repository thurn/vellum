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
mod own_amount;
mod repeat;
mod run;
mod scene;
mod widths;

use vellum_card::ManaGain;
use vellum_card::{Amount, Condition, Effect, Objects, Players};
use vellum_kernel::chosen::ChosenValue;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::bodies::Bodies;
use crate::card::{Ability, Behavior, FaceIx, Flow, ManaColor, ObjectAbility, Stop, Words};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{self, Sink};
use crate::resolution::Resolution;
use crate::state::TriggeredAbility;
use crate::state::{AbilityRef, PendingTrigger, State, Target, TriggerInfo};
use crate::table::GameTable;

pub(crate) use apart::{instead_of_drawing, resolve_apart};
pub(crate) use guess_or_pile::note_guess_or_pile;
pub(crate) use keyword::protect_next_spell;
pub(crate) use may::agrees;
pub(crate) use own_amount::{amount_for_entry, amount_for_x, amount_of_source, without_a_scene};
pub use run::Run;
pub(crate) use run::no_primitive;
pub(crate) use scene::Outcome;
use scene::Registers;
pub(crate) use scene::Scene;
pub(crate) use scene::distinct;
pub(crate) use scene::{known_mana_value, returned_mana_value};
pub(crate) use widths::{counted_amount_through, mana_product_amount};

/// Resolves the ability `resolution` is of
/// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
/// spell or ability follows its instructions in the order written."
///
/// Until it ends, the sink names the spell that causes what happens
/// ([`Sink::resolving_spell`](crate::replacement::event::Sink::resolving_spell)) and who controls the
/// spell or ability ([`Sink::resolving_for`](crate::replacement::event::Sink::resolving_for)).
#[inline]
pub fn resolve<'a, L: Layout>(game: &mut Game<'a, L>, resolution: &mut Resolution<'a, L>) -> Flow {
    let spell = resolution.entry.spell();
    let outer = std::mem::replace(&mut game.sink.resolving_spell, spell);
    let outer_for = (game.sink.resolving_for).replace(resolution.entry.controller());
    let flow = if let Some(spell) = spell
        && crate::casting::splice::has_spliced(game.state, game.table, spell.slot)
    {
        crate::casting::splice::resolve(game, resolution, resolve_own)
    } else {
        resolve_own(game, resolution)
    };
    game.sink.resolving_spell = outer;
    game.sink.resolving_for = outer_for;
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
        return modal::resolve(game, resolution, modes);
    }
    match resolution.ability.body() {
        Behavior::Custom(custom) => {
            let bodies = custom.get::<Bodies>().expect("a body made by custom_body");
            bodies.of::<L>()(game, resolution)
        }
        Behavior::Data(effect) => data(game, resolution, effect),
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
    // A mana ability has no targets (see CR 605.1a). Its body may ask a choice.
    resolve_mana(
        s,
        t,
        sink,
        activation(),
        ability,
        words,
        Some(color),
        resolve,
    )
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
#[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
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
                | vellum_card::Kinds::CommanderIdentity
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

/// Whether the condition of a static or replacement ability of the permanent in `slot`
/// holds, or it has none: its "as long as" or "while", read for the permanent as "this"
/// and its controller as "you". `ability` names it among the permanent's abilities
/// ([`crate::state::State::abilities`]): one of the face that is up, or one of a card under a
/// merged permanent, which is read as that card's ability, as its triggered abilities are
/// (see [CR 702.140e]): "A mutated permanent has all abilities of each card and token that
/// represents it."
///
/// # Panics
///
/// For a granted ability: the card table refuses a card that grants a replacement effect or
/// a rule change (`TableError::Granted`), the only abilities asked here.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[inline]
pub(crate) fn static_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    static_condition_holds_against(s, t, slot, ability, a, None)
}

pub(crate) use scene::static_players_against;

/// [`static_condition_holds`] with `attacked`, if given, as "defending player" in place of the
/// player the permanent attacks now: a creature that "can't attack if defending player controls
/// an untapped land" is asked about each player it could attack (see CR 508.1c).
#[inline]
pub(crate) fn static_condition_holds_against<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    attacked: Option<Seat>,
) -> bool {
    let Some(condition) = a.condition() else {
        return true;
    };
    if let Some(holds) = without_a_scene(s, slot, condition) {
        return holds;
    }
    let (card, face, index) = match ability {
        ObjectAbility::Own(index) => {
            let (card, face) = s.definition(slot).record(t);
            (card, face, TriggeredAbility::own(index))
        }
        ObjectAbility::Merged(..) => {
            let Some((card, face, index, _)) = s.merged_ability(t, slot, ability) else {
                return false;
            };
            (card, face, TriggeredAbility::own(index))
        }
        // "This creature doesn't untap during your untap step if it has a glyph counter on it",
        // which another card gave this permanent.
        ObjectAbility::Granted(k) => {
            let Some(grant) = s.granted_ability(slot, k) else {
                return false;
            };
            let (face, index) = grant.printed(t);
            (
                grant.card,
                face,
                TriggeredAbility::of(vellum_card::FaceAbility::Grant(index)),
            )
        }
        ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
            unreachable!("the card table refuses a condition on a lent replacement or rule change")
        }
    };
    let mut subject = ability_of(s, slot, card, face, index);
    if let Some(player) = attacked {
        // Recorded as an attack trigger records it, with the creature as its object.
        subject.info = TriggerInfo::new(
            subject.of.source,
            player,
            <L::Count as vellum_kernel::Number>::ZERO,
        );
    }
    condition_holds(s, t, &subject, a)
}

/// The ability `ability` of the object in `slot`, printed on `card`'s `face`, as the trigger
/// it would be with nothing triggering it: the object as "this" and its controller as "you".
#[inline]
pub(super) fn ability_of<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: TriggeredAbility,
) -> PendingTrigger<L> {
    ability_controlled_by(s, slot, card, face, ability, s.controller(slot))
}

/// [`ability_of`] with `controller` as "you" in place of the object's controller, which a card
/// with no owner, in a shared library or graveyard, does not have.
#[inline]
fn ability_controlled_by<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: TriggeredAbility,
    controller: Seat,
) -> PendingTrigger<L> {
    PendingTrigger {
        of: AbilityRef {
            source: Some(s.object_ref(slot)),
            card,
            face,
            ability,
            controller: controller.into(),
        },
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    }
}

/// What `read` finds of a scene of `subject` with no resolution: no resolving spell's costs or
/// targets, nothing done yet, and its source's words as they are now. A cast trigger carries
/// its source's paid costs in `subject`, and an enters trigger the X its stack entry will have
/// ([`crate::stack::trigger::trigger_x`]).
#[inline]
pub(super) fn without_resolution<L: Layout, R>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    direct_words: Option<Words>,
    read: impl FnOnce(&Scene<'_, L>) -> R,
) -> R {
    with_registers(s, t, subject, &Registers::default(), direct_words, read)
}

/// [`without_resolution`] with `registers`, what has been done or chosen so far.
#[inline]
fn with_registers<L: Layout, R>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    registers: &Registers<L>,
    direct_words: Option<Words>,
    read: impl FnOnce(&Scene<'_, L>) -> R,
) -> R {
    read(&Scene {
        s,
        t,
        subject,
        costs: None,
        x: crate::stack::trigger::trigger_x(t, subject),
        targets: &[],
        registers,
        words: subject.words.unwrap_or(crate::state::READ_NOW),
        direct_words,
    })
}

/// Whether `objects` names nothing, read for the object in `slot` as "this" and its
/// controller as "you": what an ability of it would find to act on, were it activated now
/// ([`Ability::needs`]).
#[inline]
pub(crate) fn names_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    objects: Objects,
    words: Words,
) -> bool {
    // See CR 607.2a: a linked ability finds only the cards exiled with its own source.
    if objects == Objects::ExiledWithThis {
        return s.exiled_with(t, s.object_ref(slot)).is_empty();
    }
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, Some(words), |scene| {
        scene.objects(objects).is_empty()
    })
}

/// Reads an amount through the word map of the ability being evaluated.
pub(crate) fn amount_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: vellum_card::Amount,
    words: Option<Words>,
) -> Result<u8, Full> {
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, words, |scene| scene.byte_amount(amount))
}

/// Whether `condition` holds for the permanent in `slot` as "this" and its controller as
/// "you", read through `words`: a mana ability's "Activate only if" (see CR 602.5), read
/// before it is activated.
#[cold]
#[inline(never)]
pub(crate) fn holds_for_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    condition: &Condition,
    words: Words,
) -> bool {
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, Some(words), |scene| scene.holds(condition))
}

/// [`holds_for_source`] with `player` as "you", for an ability `player` would activate from a
/// card that has no controller: one with no owner in a shared library or graveyard (see
/// CR 602.2a: "Its controller is the player who activated the ability.").
pub(crate) fn holds_for_activator<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    condition: &Condition,
    words: Words,
) -> bool {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, Some(words), |scene| scene.holds(condition))
}

/// The value of `amount`, never below zero, read for the object in `slot` as "this" and
/// `player` as "you": a static ability's "for each" as what it changes is found. A spell's own
/// ability is read with its caster as "you", whose spell it is as the cost is determined
/// (see CR 601.2f), even before the card is on the stack.
pub(crate) fn amount_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.count_amount(amount))
}

/// The card types that one or more of `objects` have, as [`Scene::types_among`] gives them, read
/// as [`amount_for`] reads an amount.
#[cold]
#[inline(never)]
pub(crate) fn types_among_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    objects: Objects,
) -> vellum_card::Types {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.types_among(objects))
}

/// [`amount_for`] for the object in `slot` as it enters the battlefield, where a filter "of the
/// chosen type" reads `chosen`, the value it has just chosen. The permanent remembers that value
/// only once it has entered, but the choice comes first (see [CR 614.12a]): "If a replacement effect
/// that modifies how a permanent enters the battlefield requires a choice, that choice is made
/// before the permanent enters the battlefield."
///
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
pub(crate) fn amount_for_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
    chosen: Option<ChosenValue<L>>,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    let registers = Registers {
        chosen,
        ..Registers::default()
    };
    with_registers(s, t, &subject, &registers, None, |scene| {
        scene.count_amount(amount)
    })
}

/// What `objects` names for `player`, as "you", with the object in `slot` as "this", outside
/// any resolution: what a permanent acts on as it enters.
#[cold]
#[inline(never)]
pub(crate) fn objects_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    objects: Objects,
) -> Bitboard<L::Slot> {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.objects(objects))
}

/// [`amount_for`] with `target` as the one target of the ability whose cost it lowers: "for each
/// color of the creature it targets", before the ability is on the stack or as its total cost is
/// found (see CR 601.2f).
#[cold]
#[inline(never)]
pub(crate) fn amount_aimed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
    target: L::Slot,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    let targets = [Target::object(
        vellum_card::SpecIx::new(0),
        s.object_ref(target),
    )];
    let mut registers = Registers::default();
    for (place, _) in crate::state::placed(&targets) {
        registers.legal.insert(place);
    }
    Scene {
        s,
        t,
        subject: &subject,
        costs: None,
        x: L::Count::default(),
        targets: &targets,
        registers: &registers,
        words: crate::state::READ_NOW,
        direct_words: None,
    }
    .count_amount(amount)
}

/// The value of `amount`, never below zero, read for the triggered ability `subject` as it is
/// put on the stack: how many modes "choose up to X" allows (see CR 700.2b).
#[cold]
#[inline(never)]
pub(crate) fn amount_of_trigger<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    amount: Amount,
) -> Result<u32, Full> {
    without_resolution(s, t, subject, None, |scene| scene.count_amount(amount))
}

/// Whether the condition of `ability`, a static ability of the object in `slot`, holds with
/// `player` as "you" ([`amount_for`]).
pub(crate) fn condition_holds_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    ability: &Ability,
) -> bool {
    condition_holds(s, t, &of_player(s, t, slot, player), ability)
}

/// Whether `condition` holds with the object in `slot` as "this" and `player` as "you",
/// such as a modal spell's cast-time extra-mode condition (see CR 601.2b).
#[cold]
#[inline(never)]
pub(crate) fn holds_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    condition: &Condition,
) -> bool {
    holds(s, t, &of_player(s, t, slot, player), condition)
}

/// The object in `slot` as the source of an ability with nothing triggering it, with `player`
/// as its controller.
fn of_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> PendingTrigger<L> {
    let (card, face) = s.definition(slot).record(t);
    ability_controlled_by(s, slot, card, face, TriggeredAbility::default(), player)
}

/// Whether an ability's condition holds, or it has none, read for `subject`: the ability
/// as the trigger it would be, with its source and its controller as "you". A triggered
/// ability's intervening "if" is read this way as it triggers and again as it resolves
/// (see [CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "When the trigger event
/// occurs, the ability checks whether the stated condition is true. The ability triggers only
/// if it is; otherwise it does nothing. If the ability triggers, it checks the stated
/// condition again as it resolves." A static ability's "as long as" or "while" is read this
/// way too, as often as it is asked.
#[inline]
pub(crate) fn condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    ability: &Ability,
) -> bool {
    condition_holds_through(s, t, subject, ability, None)
}

/// Reads an intervening condition with a grant's word map before it enters the queue.
#[inline]
pub(crate) fn condition_holds_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    ability: &Ability,
    words: Option<Words>,
) -> bool {
    ability.condition().is_none_or(|condition| {
        // see CR 720.3a: "if [condition] and this Case is not solved".
        let can_solve = ability.designation() != vellum_card::Designation::ToSolve
            || subject
                .of
                .source
                .and_then(|source| s.permanent(source))
                .is_some_and(|case| !s.is_solved(case.slot()));
        can_solve && without_resolution(s, t, subject, words, |scene| scene.holds(condition))
    })
}

/// Whether `condition` holds for a triggered ability, read for its source as "this" and its
/// controller as "you", before it is on the stack: an intervening "if" (see CR 603.4) or a state
/// trigger's condition (see CR 603.8).
pub(crate) fn holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    condition: &Condition,
) -> bool {
    holds_through(s, t, subject, condition, None)
}

/// The players that `players` names for the triggered ability `of`, read before it triggers: with
/// its source as "this" and its controller as "you", and no event or resolution to name one.
pub(crate) fn players_named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    players: Players,
) -> PlayerSet {
    let subject = PendingTrigger {
        of: *of,
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    };
    without_resolution(s, t, &subject, None, |scene| scene.players(players))
}

/// [`holds`] with the condition read through `words`, those of the text that granted the ability,
/// or through its source's if there are none.
pub(crate) fn holds_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    condition: &Condition,
    words: Option<Words>,
) -> bool {
    without_resolution(s, t, subject, words, |scene| scene.holds(condition))
}
