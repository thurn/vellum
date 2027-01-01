//! Turning a face-down permanent face up: what happens as it turns, whoever has it turn and
//! however that is paid for, and the ways it is turned with nothing paid. An effect turns it up
//! ([`turn_up_instruction`]), or a replacement effect does as it would be used ([`before_use`]).
//!
//! Implements: CR 701.40g, CR 708.8, CR 708.11

use vellum_card::{
    Ability, Cost, ExceptIx, Filter, ManaCost, Objects, Prompt, Purpose, Replaced, Replacement,
    Rewrite, Span, Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::profile::Stops;
use vellum_kernel::reference::Permanent;

use crate::actions::attach;
use crate::bitboard::Bitboard;
use crate::card::{CardDef, Stop, Types};
use crate::continuous::layers;
use crate::continuous::rule_change::cant_turn_face_up;
use crate::decision::{Candidates, Choice, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{self, Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement;
use crate::replacement::event::{self, Event, Sink};
use crate::state::{Count, Duration, FaceUpPayment, Flag, Pending, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::{self, counters::Putter};

/// Turns the face-down `permanent` face up, as `by` does with the special action or an effect
/// they control. It is the same permanent ([CR 708.8]): "Any abilities relating to the
/// permanent entering the battlefield don't trigger and don't have any effect, because the
/// permanent has already entered the battlefield." So only what it does as it is turned face up,
/// and then what triggers on that, happens.
///
/// Every way of turning a permanent on the battlefield face up comes here.
///
/// [CR 708.8]: https://yawgatog.com/resources/magic-rules/#R7088
pub(super) fn turned_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    by: Seat,
    can_pause_special: bool,
) -> Result<(), Full> {
    s.turn_face_up(t, permanent);
    note_face_down_play(s, t, by)?;
    layers::refresh(s, t, sink)?;
    if t.can(Capability::TurnedUpThisTurn) {
        s.note_turned_up(permanent.into())?;
    }
    crate::game::designations::check_permanents(s, t, sink)?;
    if t.can(Capability::ActsAsTurnedUp)
        && !act_as_turned_up(s, t, sink, permanent, can_pause_special)?
    {
        return Ok(());
    }
    let turned = Event::TurnedFaceUp {
        object: permanent.into(),
        by,
    };
    event::settle(s, t, sink, turned)
}

/// A choice a permanent's own "as this is turned face up" ability asks while turning face up
/// (see [CR 708.11]).
///
/// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
#[derive(Clone, Copy)]
enum TurnUpChoice {
    /// "As this creature is turned face up, it becomes your choice of [forms]" (see CR 707.2).
    Form(&'static [ExceptIx]),
    /// "You may choose another creature on the battlefield. If you do, until this creature is
    /// turned face down, it becomes a copy of that creature" (see CR 707.9).
    Copy {
        of: &'static Filter,
        except: Option<ExceptIx>,
    },
    /// "You may attach it to a creature" (see CR 701.3a).
    Attach(&'static Filter),
}

/// The first "as this is turned face up" ability of the face-up permanent in `slot` that asks a
/// choice, if any.
fn pending_choice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(&'static Ability, TurnUpChoice)> {
    replacement::statics(s, t, slot, |_, r| turn_up_choice(r))
        .next()
        .map(|(_, ability, choice)| (ability, choice))
}

/// The choice that `r` asks as its permanent is turned face up, if it asks one.
fn turn_up_choice(r: &'static Replacement) -> Option<TurnUpChoice> {
    match (r.replaces, r.rewrite) {
        (Replaced::ThisTurnedFaceUp, Rewrite::EntersAsForm(forms)) => {
            Some(TurnUpChoice::Form(forms))
        }
        (Replaced::ThisTurnedFaceUp, Rewrite::EnterAsCopy { of, except, .. }) => {
            Some(TurnUpChoice::Copy { of, except })
        }
        (Replaced::ThisTurnedFaceUp, Rewrite::MayAttachTo(among)) => {
            Some(TurnUpChoice::Attach(among))
        }
        _ => None,
    }
}

/// The decision for the turn-up choice of the face-up permanent in `slot`, used both inline
/// (through [`replacement::answer`]) and when a special action pauses in
/// [`Pending::TurningFaceUp`].
#[cold]
#[inline(never)]
pub(super) fn choice_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Decision<L>, Full> {
    let (_, choice) = pending_choice(s, t, slot).expect("a turn-up choice");
    let controller = s.controller(slot);
    match choice {
        TurnUpChoice::Form(forms) => {
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            for form in forms {
                options.push(Opt::Number(L::Count::from(form.get())))?;
            }
            Ok(Decision::options(
                controller,
                DecisionKind::Mode,
                options,
                Prompt::new(Purpose::Form),
            )
            .about(Bitboard::single(slot)))
        }
        TurnUpChoice::Copy { of, .. } => {
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            options.push(Opt::Done)?;
            // "Another creature": never the permanent itself.
            let others: Bitboard<L::Slot> = s.battlefield().iter().copied().collect();
            let eligible =
                others.filter(|p| p != slot && of.matches(s, t, p, controller, &Words::NONE));
            Candidates::<L>::extend_options(&mut options, eligible, |out, p| {
                out.push(Opt::Object(p))
            })?;
            Ok(Decision::options(
                controller,
                DecisionKind::ChooseUpTo,
                options,
                Prompt::new(Purpose::EnterAsCopy).most(1),
            )
            .about(Bitboard::single(slot)))
        }
        // No target, so hexproof and shroud do not matter. Protection does, and so does what the
        // Aura can enchant.
        TurnUpChoice::Attach(among) => {
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            options.push(Opt::Done)?;
            let here: Bitboard<L::Slot> = s.battlefield().iter().copied().collect();
            let hosts = here.filter(|p| {
                p != slot
                    && among.matches(s, t, p, controller, &Words::NONE)
                    && attach::may_attach(s, t, slot, p)
            });
            Candidates::<L>::extend_options(&mut options, hosts, |out, p| {
                out.push(Opt::Object(p))
            })?;
            Ok(Decision::options(
                controller,
                DecisionKind::ChooseUpTo,
                options,
                Prompt::new(Purpose::AttachTo).most(1),
            )
            .about(Bitboard::single(slot)))
        }
    }
}

/// Applies the player's answer `option` to the turn-up choice of `permanent`.
///
/// For [`TurnUpChoice::Form`], the chosen form modifies copiable values (see [CR 707.2]):
/// "The copiable values are the values derived from the text printed on the object ... as
/// modified by other copy effects, by its face-down status, and by “as . . . enters” and
/// “as . . . is turned face up” abilities that set power and toughness (and may also set
/// additional characteristics)."
///
/// Returns whether the permanent became a copy.
///
/// For [`TurnUpChoice::Copy`], "the copy acquires the copiable values of the original object's
/// characteristics" (see CR 707.2), with the exception as part of them (see CR 707.9b), until it
/// is turned face down.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
fn apply_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    option: Opt<L>,
) -> Result<bool, Full> {
    let slot = permanent.slot();
    let Some((ability, choice)) = pending_choice(s, t, slot) else {
        return Ok(false);
    };
    match choice {
        TurnUpChoice::Form(forms) => {
            let form = if let Opt::Number(n) = option {
                forms
                    .iter()
                    .copied()
                    .find(|f| L::Count::from(f.get()) == n)
                    .unwrap_or(forms[0])
            } else {
                forms[0]
            };
            crate::coverage::hit(ability);
            let (card, face_up) = s.copiable(slot).record(t);
            let values = s.copiable(slot).recorded(t).with_addition_read(
                Addition::new(card, face_up, form),
                t,
                &s.words_of(slot),
            )?;
            // A form chosen by the abilities of what it copies ends with that copy.
            let duration = if s.copies_until_turned_face_down(slot) {
                Duration::UntilTurnedFaceDown
            } else {
                Duration::Indefinite
            };
            s.become_copy(t, card, permanent, values, duration)?;
            Ok(false)
        }
        TurnUpChoice::Copy { except, .. } => {
            let Opt::Object(copied) = option else {
                return Ok(false);
            };
            crate::coverage::hit(ability);
            let (card, face_up) = s.copiable(slot).record(t);
            let mut values = s.copiable_to_copy(copied).recorded(t);
            let kept = crate::zones::tokens::inherited(t, values, s.inherited(t, copied));
            if let Some(except) = except {
                let except = Addition::listed(t, card, face_up, except);
                let own = s.copiable(slot);
                values = values.with_addition_of(except, t, &s.words_of(slot), own)?;
            }
            s.become_copy(t, card, permanent, values, Duration::UntilTurnedFaceDown)?;
            s.inherit(t, slot, kept)?;
            Ok(true)
        }
        TurnUpChoice::Attach(_) => {
            let Opt::Object(host) = option else {
                return Ok(false);
            };
            crate::coverage::hit(ability);
            attach::onto(&mut Game::new(s, t, sink), slot, host, Types::CREATURE)?;
            Ok(false)
        }
    }
}

/// Whether the permanent in `slot`, which has just become a copy as it turned face up, now has
/// an ability of what it copies that has it choose a form. The "as this is turned face up"
/// abilities it gains apply to it ([CR 708.11]). One that would have it copy again is left out,
/// since that is the ability which made it the copy.
///
/// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
fn asks_form<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    matches!(pending_choice(s, t, slot), Some((_, TurnUpChoice::Form(_))))
}

/// Pauses the special action for the turn-up choice of the face-up permanent in `slot`.
fn ask_turn_up_choice<L: Layout>(s: &mut State<L>, slot: L::Slot) {
    s.ask(Pending::TurningFaceUp {
        slot,
        cost: Cost::mana(ManaCost::default()),
        payment: FaceUpPayment::Mana(ManaCost::default()),
    });
}

/// Finishes turning `permanent` face up once the player answered its paused special-action
/// turn-up choice with `option`: applies the choice, any counters, refreshes layers, and settles
/// [`Event::TurnedFaceUp`].
#[cold]
#[inline(never)]
pub(super) fn finish_with_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    by: Seat,
    option: Opt<L>,
) -> Result<(), Full> {
    let copied = apply_choice(s, t, sink, permanent, option)?;
    layers::refresh(s, t, sink)?;
    let slot = permanent.slot();
    if copied && asks_form(s, t, slot) {
        ask_turn_up_choice(s, slot);
        return Ok(());
    }
    apply_turned_up_counters(s, t, sink, permanent)?;
    layers::refresh(s, t, sink)?;
    let turned = Event::TurnedFaceUp {
        object: permanent.into(),
        by,
    };
    event::settle(s, t, sink, turned)
}

/// Has the permanent, which has just turned face up, do what its own abilities say it does as it is
/// turned face up ([CR 708.11]): "If a face-down permanent would have an 'As [this permanent] is
/// turned face up . . .' ability after it's turned face up, that ability is applied while that
/// permanent is being turned face up, not afterward." The abilities are those it has now, so one
/// that lost them all does nothing. Returns `false` if a special action paused for a choice.
///
/// Out of line: only a game with a card that says so comes here.
///
/// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
#[cold]
#[inline(never)]
fn act_as_turned_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    can_pause_special: bool,
) -> Result<bool, Full> {
    let slot = permanent.slot();
    let mut asks = pending_choice(s, t, slot).is_some();
    while asks {
        let d = choice_decision(s, t, slot)?;
        let option = if sink.asking.is_open() {
            let picked = replacement::answer(s, sink, &d)?;
            d.candidates
                .option(picked)
                .or_else(|| d.candidates.object(picked).map(Opt::Object))
                .expect("a turn-up choice")
        } else if can_pause_special && (d.len() > 1 || s.profile().stops == Stops::Forced) {
            ask_turn_up_choice(s, slot);
            return Ok(false);
        } else {
            d.candidates
                .option(Choice(0))
                .or_else(|| d.candidates.object(Choice(0)).map(Opt::Object))
                .expect("a turn-up choice")
        };
        let copied = apply_choice(s, t, sink, permanent, option)?;
        layers::refresh(s, t, sink)?;
        asks = copied && asks_form(s, t, slot);
    }
    apply_turned_up_counters(s, t, sink, permanent)?;
    layers::refresh(s, t, sink)?;
    Ok(true)
}

/// Applies every "as this is turned face up, put counters on it" ability of `permanent`.
fn apply_turned_up_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let controller = s.controller(slot);
    let abilities: Vec<_> =
        replacement::statics(s, t, slot, |_, r| match (r.replaces, r.rewrite) {
            (Replaced::ThisTurnedFaceUp, Rewrite::EntersWithCounters(kind, &n)) => Some((kind, n)),
            _ => None,
        })
        .collect();
    let mut counters = Vec::with_capacity(abilities.len());
    for (_, ability, (kind, amount)) in abilities {
        crate::coverage::hit(ability);
        let n = interpret::amount_for(s, t, slot, controller, amount)?;
        counters.push((kind, L::Count::try_from_u64(n.into()).ok_or(Full::here())?));
    }
    for (kind, n) in counters {
        let mut game = Game::new(s, t, sink);
        zones::counters::add(&mut game, permanent, kind, n, Putter::effect(controller))?;
    }
    Ok(())
}

/// Notes for the turn that a permanent entered face down under `player`'s control or that
/// `player` turned one face up ([`Count::FaceDownPlays`]), once however often either happens.
/// Nothing, in a game with no card that asks.
pub(crate) fn note_face_down_play<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), Full> {
    let noted = s.counted(t, Count::FaceDownPlays, Span::ThisTurn, player);
    if noted.is_zero() {
        s.count(t, Count::FaceDownPlays, player)?;
    }
    Ok(())
}

/// Whether an effect that turns the permanent in `slot` face up would do so: it is face down, a
/// card that isn't an instant or sorcery card represents it (see CR 701.40g), and nothing says
/// that it can't be turned face up.
pub(crate) fn can_turn_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).face().is_face_down()
        && !cant_turn_face_up(s, t, slot)
        && s.represented_def(t, slot)
            .is_some_and(|card| !is_instant_or_sorcery(card))
}

/// Whether the front face of `card`, which a face-down permanent turns up with, is an instant or
/// a sorcery.
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn is_instant_or_sorcery(card: &CardDef) -> bool {
    card.front().is_instant_or_sorcery()
}

/// Whether the object in `slot` is face down and an instant or sorcery card is what lies there. A
/// card exiled face down has no types to read, and still can't enter the battlefield (see
/// CR 400.4a).
#[inline]
pub(crate) fn hides_instant_or_sorcery<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    s.object(slot).face().is_face_down()
        && s.represented_def(t, slot)
            .is_some_and(is_instant_or_sorcery)
}

/// [`vellum_card::Effect::TurnFaceUp`]: "turn [permanents] face up", with nothing paid. A
/// face-down permanent represented by an instant or sorcery card is only revealed ([CR 701.40g]):
/// "If a manifested permanent that's represented by an instant or sorcery card would turn face up,
/// its controller reveals it and leaves it face down." A face-down card in exile is turned up
/// whatever card it is, as The Creation of Avacyn says ([`State::turn_face_up_in_exile`]). The
/// outcome is the objects turned up.
///
/// [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
pub(crate) fn turn_up_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(objects);
    let by = run.you();
    let mut turned = Bitboard::EMPTY;
    let exiled = named & run.state().in_zone(Zone::Exile);
    for &slot in run.in_game_order(exiled)?.iter() {
        let game = run.game();
        if game.state.object(slot).face().is_face_down() {
            game.state.turn_face_up_in_exile(game.sink, by, slot);
            turned.insert(slot);
        }
    }
    if !turned.is_empty() {
        // A static ability may count the cards in exile, and the next instruction reads permanents.
        let game = run.game();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let named = run.permanents(objects).slots();
    for &slot in run.in_game_order(named)?.iter() {
        let (game, _) = run.resolving();
        let (s, t) = (&mut *game.state, game.table);
        let down = s.object(slot).face().is_face_down();
        if can_turn_up(s, t, slot) {
            let permanent = s.permanent_at(slot).expect("a permanent named");
            // No cost was paid, so no X was chosen for one.
            s.take_x(slot, L::Count::ZERO)?;
            turned_up(s, t, game.sink, permanent, by, false)?;
            turned.insert(slot);
        } else if down
            && !cant_turn_face_up(s, t, slot)
            && s.represented_def(t, slot)
                .is_some_and(is_instant_or_sorcery)
        {
            s.reveal(game.sink, s.controller(slot), slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), turned))
}

/// Whether a permanent turned face up now may ask its controller something as it turns
/// ([`TurnUpChoice`]), so that whatever may turn one up has to run where it can stop: a resolution,
/// which an effect of any kind may have turn up any face-down permanent. One AND in a game
/// with no card that does something as it is turned face up.
#[inline]
pub(crate) fn turning_up_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::ActsAsTurnedUp) && some_may_ask(s, t, |_| true)
}

/// [`turning_up_may_ask`] for what turns up only a permanent that it uses ([`before_use`]): an
/// attack, a block, combat damage or a payment.
#[inline]
pub(crate) fn use_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::ActsAsTurnedUp) && some_may_ask(s, t, |slot| s.turns_up_when_used(slot))
}

/// Whether a face-down permanent that `turns` picks may ask as it turns face up. A card that only
/// puts counters on itself as it is turned up asks nothing. A permanent that is a copy
/// of something may have any ability once it is face up.
#[cold]
#[inline(never)]
fn some_may_ask<L: Layout>(s: &State<L>, t: &GameTable, turns: impl Fn(L::Slot) -> bool) -> bool {
    s.battlefield().iter().any(|&slot| {
        let o = s.object(slot);
        o.face().is_face_down()
            && turns(slot)
            && (o.flags().has(Flag::Copy)
                || t.def(s.own_card(slot)).faces.iter().any(|face| {
                    (face.abilities.iter())
                        .filter_map(Ability::replacement)
                        .any(|r| turn_up_choice(r).is_some())
                }))
    })
}

/// Turns the face-down permanent in `slot` face up first if it would now be used and remembers
/// that it is turned face up then ([`crate::state::Memo::TurnsUpWhenUsed`]): Illusionary
/// Mask's "If the creature that spell becomes as it resolves has not been turned face up and
/// would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up
/// and assigns or deals damage, is dealt damage, or becomes tapped." The event that would use
/// it then happens to the permanent face up. The rules call this as the permanent would
/// become tapped, assign combat damage, or deal or be dealt damage.
///
/// Turning it face up uses no stack and can't be responded to, as the card's ruling says of a
/// replacement effect (see [CR 614.1a]): "Effects that use the word 'instead' are replacement
/// effects." It applies before any other replacement or prevention of the same event, which
/// all still apply to the permanent face up. One AND in a game where nothing is cast face
/// down.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[inline]
pub(crate) fn before_use<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !t.can(Capability::Morph) {
        return Ok(());
    }
    turn_up_if_used(s, t, sink, slot)
}

#[cold]
#[inline(never)]
fn turn_up_if_used<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !s.object(slot).face().is_face_down()
        || !s.turns_up_when_used(slot)
        || cant_turn_face_up(s, t, slot)
    {
        return Ok(());
    }
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(());
    };
    let controller = s.controller(slot);
    s.take_x(slot, L::Count::ZERO)?;
    turned_up(s, t, sink, permanent, controller, false)
}
