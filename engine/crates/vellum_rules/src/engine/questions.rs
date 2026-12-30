//! The engine's open decision and the legal actions it can offer.
//!
//! Implements: CR 724.5

use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, Prompt, Purpose};
use crate::casting::color_for_life::special;
use crate::casting::land::face::{self, land_face};
use crate::casting::land::{
    Asked, answer_paying, choosing_page, copying_decision, enter_answered, enter_as, enter_chosen,
    enter_or_choose, paying_decision, permitted_lands, rule_lands, self_permitted_lands,
};
use crate::continuous::{land_plays, rule_change};
use crate::decision::{Answers, Candidates, Choice, Decision, DecisionKind, OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::game::{cancel_delayed, commander_color, companion, mulligan_action, plot_top, start};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::objects::room;
use crate::observation::Observation;
use crate::replacement::event::Sink;
use crate::scratch::Scratch;
use crate::state::{Pending, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use crate::turn::paused_step;
use crate::{
    casting, combat, continuous::arrival_timestamps, interpret::catalog, mana, objects::face_down,
    sba, stack::resolve, stack::trigger, turn, zones::piles,
};
use vellum_kernel::chosen::ANOTHER;
use vellum_kernel::reference::Hand;

use super::{act, collapse};

/// The open decision, a pure function of the state, so `apply` recomputes rather than
/// remembers it. The sink only counts the payment solver's runs. It is built as its own
/// player's to answer: `next` gives it to the player controlling them, if one does
/// ([`controlled`]).
///
/// A `Small` game whose payability check could not scan the player's mana sources in its
/// layout answered "may be payable" for a spell without computing it
/// ([`crate::mana::approximate`]). Its decision may list a spell the player cannot pay for, and
/// answering that choice in the `Large` game it widens to would be out of range. So the decision
/// is `Full` instead, which makes the game widen first and list only what the player can pay for.
pub fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Decision<L>, Full> {
    let built = unchecked_decision(s, t, sink);
    if built.is_ok() && lists_unpriced::<L>() {
        return Err(Full::here());
    }
    built
}

/// [`decision`] before its check of what it lists: the caller asks [`lists_unpriced`] next, and
/// treats the decision as `Full` if it says so. The engine's own loop reads decisions this way
/// because the check inside [`decision`] makes the compiler copy each one twice.
#[inline]
pub(super) fn unchecked_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Decision<L>, Full> {
    crate::mana::approximate::take();
    decision_of(s, t, sink)
}

/// Whether the decision just built may list a spell on a payability answer that was assumed
/// ([`crate::mana::approximate`]), in a layout that can still widen.
#[inline]
pub(super) fn lists_unpriced<L: Layout>() -> bool {
    crate::mana::approximate::take() && std::mem::size_of::<L::Mana>() == 1
}

#[allow(clippy::too_many_lines)]
fn decision_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Decision<L>, Full> {
    // Each arm returns its result as it is, so a decision is built once, in place. Rare arms are
    // out of line: inlined, they gave every priority decision a stack frame of 44 KB to touch.
    match *s.pending() {
        Pending::None => match trigger::next_to_stack(s, t) {
            Some((player, triggers)) => {
                let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
                for &i in triggers.iter() {
                    list.push(Opt::Trigger(i))?;
                }
                let (kind, order) = (DecisionKind::TriggerOrder, Purpose::TriggerOrder);
                Ok(Decision::options(player, kind, list, Prompt::new(order)))
            }
            None => priority_decision(s, t),
        },
        Pending::PlayOrDraw { chooser } => options(
            chooser,
            DecisionKind::PlayOrDraw,
            &[Opt::Play, Opt::Draw],
            Prompt::new(Purpose::PlayOrDraw),
        ),
        Pending::Mulligans => match start::mulligan_question(s) {
            (p, true) => Ok(Decision::objects(
                p,
                DecisionKind::ChooseObject,
                collapse(s, mulligan_action::bottomable(s, t, p)),
                Prompt::new(Purpose::PutOnBottom).most(u16::from(s.player(p).to_bottom())),
            )),
            // The question is about the hand to keep.
            (p, false) => {
                let mut choices: L::Queue<Opt<L>, OPTIONS> = Default::default();
                choices.push(Opt::Keep)?;
                choices.push(Opt::Mulligan)?;
                if start::may_free_mulligan(s, t, p) {
                    choices.push(Opt::FreeMulligan)?;
                }
                let cards = collapse(s, mulligan_action::cards(s, t, p));
                Candidates::<L>::extend_options(&mut choices, cards, |out, card| {
                    out.push(Opt::Object(card))
                })?;
                let (kind, about) = (DecisionKind::KeepOrMulligan, turn::hand(s, p));
                Ok(
                    Decision::options(p, kind, choices, Prompt::new(Purpose::Mulligan))
                        .about(about),
                )
            }
        },
        Pending::Discard(_) => {
            let p = s.turn().active();
            let count = turn::cleanup_discards(s, t);
            Ok(Decision::objects(
                p,
                DecisionKind::ChooseObject,
                collapse(s, turn::hand(s, p)),
                Prompt::new(Purpose::Cleanup).most(u16::try_from(count).unwrap_or(u16::MAX)),
            ))
        }
        Pending::LegendRule { kept } => {
            Ok(sba::legend_decision(s, t, kept).expect("a legend-rule group without a keeper"))
        }
        Pending::OrderEntered { group } => Ok(arrival_timestamps::decision(s, group)),
        Pending::ArrangePiles { group } => Ok(piles::decision(s, group)),
        Pending::CommandZone { .. } => crate::zones::command::decision(s),
        Pending::ChooseProtector { battle } => combat::battles::decision(s, t, battle),
        Pending::ChooseSector { creature } => sba::sectors::decision(s, creature),
        Pending::Exert { attacker } => combat::attack_choices::decision(s, attacker),
        Pending::Enlist { attacker, .. } => combat::attack_choices::enlist_decision(s, attacker),
        Pending::KeepTapped { kept, types } => turn::untap_choice::decision(s, t, kept, types),
        Pending::UntapOfType { asked, .. } => turn::untap_type::decision(s, t, asked),
        Pending::LimitUntap { kept, picked } => turn::untap_limit::decision(s, t, kept, picked),
        Pending::ReplaceDestruction { ref chosen } => {
            sba::replaced::decision(s, t, chosen.as_slice())
        }
        // The active player plays the land (see CR 305.3). A shared graveyard card
        // has no owner until the move, and a card played from exile may belong to someone else.
        Pending::EnterPayingLife { slot, life, .. } => Ok(options(
            s.turn().active(),
            DecisionKind::YesNo,
            &[Opt::Yes, Opt::No],
            Prompt::new(Purpose::PayLife).count(u16::from(life)),
        )?
        .about(Bitboard::single(slot))),
        Pending::EnterPaying {
            slot,
            face,
            pay_life,
            picked,
            copied,
        } => {
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            paying_decision(s, t, slot, asked, picked)
        }
        Pending::EnterCopying { slot, face, .. } => copying_decision(s, t, slot, face),
        // The question is about the permanent whose mana ability is being activated.
        Pending::ManaColor { slot, ability } => {
            // Only the colors the ability names: "Add {U} or {B}." asks between those two.
            // An ability whose colors depend on the game names none, and asks any color.
            let kinds = s
                .abilities(t, slot)
                .find(|&(a, _)| a == ability)
                .map_or(0, |(_, a)| a.produces().colors);
            catalog::decision_among(
                t,
                s.controller(slot),
                ChosenKind::Color,
                Prompt::new(Purpose::ManaColor),
                Bitboard::single(slot),
                |n| kinds == 0 || kinds & (1 << n) != 0,
            )
        }
        Pending::Outlet {
            slot,
            ability,
            paid,
        } => mana::outlet_decision(s, t, slot, ability, paid),
        Pending::ManaType(crate::state::ManaType {
            source,
            player,
            kinds,
            remaining,
            ..
        }) => {
            let slot = source.slot;
            let most =
                u16::try_from(vellum_kernel::UnsignedNumber::to_u64(remaining)).unwrap_or(u16::MAX);
            let prompt = Prompt::new(Purpose::ManaColor).most(most);
            if kinds & (1 << crate::card::ManaColor::Colorless.index()) == 0 {
                catalog::decision_among(
                    t,
                    player,
                    ChosenKind::Color,
                    prompt,
                    Bitboard::single(slot),
                    |n| kinds & (1 << n) != 0,
                )
            } else {
                let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
                for (k, &color) in crate::card::ManaColor::ALL.iter().enumerate() {
                    if kinds & (1 << k) != 0 {
                        list.push(Opt::Mana { slot, color })?;
                    }
                }
                Ok(
                    Decision::options(player, DecisionKind::ChooseObject, list, prompt)
                        .about(Bitboard::single(slot)),
                )
            }
        }
        Pending::ManaPrice {
            slot,
            ability,
            remaining,
            ..
        } => mana::mana_price_decision(s, t, sink, slot, ability, remaining),
        // The question is about the land entering.
        Pending::EnterChoosing {
            slot,
            face,
            page,
            pay_life,
            copied,
        } => {
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            Ok(choosing_page(s, t, slot, page, asked)?.0)
        }
        Pending::DeclareAttackers { attacker, .. } => combat::attack_decision(s, t, attacker),
        Pending::AgreeToAttack => combat::attack_agreement::decision(s, t),
        Pending::PayingToAttack { remaining } => {
            combat::attack_cost::decision(s, t, sink, remaining)
        }
        Pending::PayingPartsToAttack { .. } | Pending::PayingPartsToBlock { .. } => {
            Ok(combat::attack_parts::decision(s, t))
        }
        Pending::PayingToBlock { remaining, .. } => {
            combat::block_cost::decision(s, t, sink, remaining)
        }
        Pending::AgreeToBlock { .. } => combat::block_cost::agreement(s, t),
        Pending::DeclareBlockers { blocker, .. } => combat::block_decision(s, t, blocker),
        Pending::CombatDamage {
            source, ref lethal, ..
        } => combat::division_decision(s, t, source, lethal.as_slice()),
        Pending::ExactCombatDamage(ref dividing) => combat::exact_decision(s, t, dividing),
        Pending::Casting(c) => casting::decision(s, t, sink, &c),
        Pending::TurningFaceUp {
            slot,
            cost,
            payment,
        } => face_down::decision(s, t, sink, slot, cost, payment),
        Pending::Companion { chooser } => companion::decision(s, t, chooser),
        Pending::CommanderColor { slot } => commander_color::decision(s, t, slot),
        Pending::CompanionPayment { player, remaining } => {
            companion::payment_decision(s, t, sink, player, remaining)
        }
        Pending::CancelDelayedPayment {
            player, remaining, ..
        } => cancel_delayed::payment_decision(s, t, sink, player, remaining),
        Pending::UnlockingDoor {
            player, remaining, ..
        } => room::payment_decision(s, t, sink, player, remaining),
        Pending::ColorForLife(paying) => special::decision(s, t, paying),
        Pending::PlottingTop { .. } => plot_top::decision(s, t, sink),
        Pending::ManaAction(ref action) => super::mana_action::decision(s, t, action),
        Pending::Resolving(ref r)
        | Pending::StepActions(ref r)
        | Pending::TurnStart(ref r)
        | Pending::ReplacingLoss(ref r)
        | Pending::Returning(ref r) => Ok(r.question.clone()),
    }
}

fn options<L: Layout>(
    player: Seat,
    kind: DecisionKind,
    opts: &[Opt<L>],
    prompt: Prompt,
) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &o in opts {
        list.push(o)?;
    }
    Ok(Decision::options(player, kind, list, prompt))
}

/// The priority holder's legal actions, passing first.
///
/// [CR 117.1](https://yawgatog.com/resources/magic-rules/#R1171): "The player with priority
/// may cast spells, activate abilities, and take special actions."
pub(crate) fn priority_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Result<Decision<L>, Full> {
    let player = s.turn().priority();
    let mut d: Decision<L> = Decision {
        player,
        decider: player,
        kind: DecisionKind::Priority,
        candidates: Candidates::Options(Default::default()),
        prompt: Prompt::new(Purpose::Priority),
        about: Bitboard::EMPTY,
        filter: None,
    };
    let Candidates::Options(list) = &mut d.candidates else {
        unreachable!("built with options");
    };
    list.push(Opt::Pass)?;
    if let Ok(lands) = playable_lands(s, t, player) {
        let lands = collapse(s, lands);
        if t.can(Capability::TwoLandFaces) {
            face::offer(s, t, player, lands, list)?;
        } else {
            Candidates::<L>::extend_options(list, lands, |out, slot| {
                out.push(Opt::PlayLand(slot))
            })?;
        }
    }
    casting::priority_options(s, t, player, list)?;
    mana::instant_options(s, t, player, list)?;
    super::special_actions::options(s, t, player, list)?;
    // Last, as the options a full list leaves out: the payment taps for itself.
    if s.profile().floats_for(player) {
        mana::standalone_options(s, t, player, list);
    }
    Ok(d)
}

/// The lands available before interchangeable cards are collapsed. See [CR 305.1]:
/// "A player who has priority may play a land card from their hand during a main phase
/// of their turn when the stack is empty."
///
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
#[inline]
pub(crate) fn playable_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<Bitboard<L::Slot>, Refusal<L>> {
    if !turn::land_play_timing(s, player) {
        return Err(Refusal::Timing { by: None });
    }
    let mut lands = if t.changes_land_plays() {
        changed_lands(s, t, player)?
    } else if s.player(player).lands_played() < t.format().lands_each_turn() {
        lands_in_hand(s, t, player)
    } else {
        return Err(Refusal::LandPlayed);
    };
    if s.cast_permissions().next().is_some() {
        lands |= permitted_lands(s, t, player);
    }
    Ok(lands)
}

/// The land cards in `player`'s hand.
#[inline]
fn lands_in_hand<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    turn::hand(s, player).filter(|slot| land_face(s, t, slot).is_some())
}

/// The lands `player` may play in a game with a card that changes land plays: those of their hand,
/// unless a rule change stops them from playing lands from there (see [CR 101.2]): "When a rule
/// or effect allows or directs something to happen, and another effect states that it can't
/// happen, the "can't" effect takes precedence." Then those in other zones that something lets
/// them play. A permission to play one card ([`permitted_lands`]) is read by the caller.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[cold]
#[inline(never)]
fn changed_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<Bitboard<L::Slot>, Refusal<L>> {
    if land_plays::land_plays_left(s, t, player) == 0 {
        return Err(Refusal::LandPlayed);
    }
    let by_rule = if t.rules_of(RuleKind::PlayLandsFrom).is_empty() {
        Bitboard::EMPTY
    } else {
        rule_lands(s, t, player, None)
    };
    let in_hand = if rule_change::prohibits_play_land_from_zone(s, t, player, (Zone::Hand, true)) {
        Bitboard::EMPTY
    } else {
        lands_in_hand(s, t, player).filter(|slot| !face::only_prohibited_names(s, t, player, slot))
    };
    let exiled = crate::casting::exiled_lands(s, t, player);
    let theirs = crate::casting::opponents_lands(s, t, player);
    Ok(in_hand | by_rule | self_permitted_lands(s, t, player) | exiled | theirs)
}

/// Why the viewer may neither cast the card in `slot`, from their hand, nor play it as a land
/// at their priority now, for a client to say why it isn't offered: the first rule the most
/// nearly legal way of playing it breaks. None if one way is legal. It reads what their
/// priority's candidates do, so it tells them nothing they don't know.
///
/// See [CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051): "A player who has priority
/// may play a land card from their hand during a main phase of their turn when the stack is
/// empty." See [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052): "A player can
/// normally play one land during their turn".
pub fn refusal<L: Layout>(
    obs: Observation<'_, L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<Refusal<L>> {
    let (s, player) = (obs.shown(), obs.viewer());
    let land = match land_face(s, t, slot) {
        None => None,
        // "You can't play lands": the reason a prohibited spell gives too.
        Some(_)
            if rule_change::prohibits_play_land_from_zone(
                s,
                t,
                player,
                rule_change::zone_for(s, player, slot),
            ) || face::only_prohibited_names(s, t, player, slot) =>
        {
            Some(Refusal::Timing { by: None })
        }
        Some(_) if turn::may_play_land(s, t, player) => return None,
        Some(_) if casting::sorcery_timing(s, player) => Some(Refusal::LandPlayed),
        Some(_) => Some(Refusal::Timing { by: None }),
    };
    // A full capacity leaves the reason unknown.
    casting::refusal(s, t, player, slot, land).ok().flatten()
}

/// Gives `d`, built for the player who answers it, to the player controlling them this turn, if
/// one does ([`State::decider`]; [CR 724.5]): "While controlling another player, a player
/// makes all choices and decisions the controlled player is allowed to make or is told to
/// make by the rules or by any objects." Set only on a decision `next` returns, rather than
/// where each is built, so that a game no one controls never moves a decision once more, and
/// a decision answered silently skips it. Out of line and taking the decision by value, so
/// the common path neither calls it nor borrows its decision.
///
/// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
#[cold]
#[inline(never)]
pub(crate) fn controlled<L: Layout>(s: &State<L>, mut d: Decision<L>) -> Decision<L> {
    d.decider = s.decider(d.decider);
    d
}

/// Answers a question of the casting machine, a paused resolution, if one is open, or one of the rules' own questions that a general kind asks: the
/// pending state says which question it is, where the kind says only the form of its answer.
#[allow(clippy::too_many_lines)]
pub(super) fn perform_machine<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    d: &Decision<L>,
    c: Choice,
) -> Option<Result<(), Full>> {
    let object = || d.candidates.object(c).expect("an object choice");
    Some(match *s.pending() {
        Pending::ManaAction(_) => unreachable!("mana actions are replayed before the machine"),
        Pending::Resolving(ref r) => {
            crate::resolution::record_choice(d, c, r.asks_hidden(), |word| s.record_answer(word))
                .and_then(|()| resolve::resolve(s, t, x, a))
        }
        Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::Returning(_) => {
            crate::resolution::record_choice(d, c, false, |word| s.record_answer(word))
                .and_then(|()| paused_step::run_again(s, t, x, a))
        }
        Pending::Casting(casting) => {
            let (option, object) = (d.candidates.option(c), d.candidates.object(c));
            act(s, &mut x.events, d.player, option);
            let done = casting::perform(s, t, &mut x.events, casting, option, object);
            x.events.leave();
            done
        }
        Pending::TurningFaceUp {
            slot,
            cost,
            payment,
        } => {
            let option = d
                .candidates
                .option(c)
                .or_else(|| d.candidates.object(c).map(Opt::Object))
                .expect("a payment");
            act(s, &mut x.events, d.player, None);
            let done = face_down::perform(s, t, &mut x.events, slot, cost, payment, option);
            x.events.leave();
            done
        }
        Pending::Companion { chooser } => {
            let option = d.candidates.option(c);
            act(s, &mut x.events, d.player, None);
            let done = companion::answer(s, t, &mut x.events, chooser, option);
            x.events.leave();
            done
        }
        Pending::CommanderColor { slot } => {
            let option = d.candidates.option(c);
            act(s, &mut x.events, d.player, None);
            let done = commander_color::answer(s, t, &mut x.events, slot, option);
            x.events.leave();
            done
        }
        Pending::CompanionPayment { player, remaining } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let done = companion::pay(s, t, &mut x.events, player, remaining, option);
            x.events.leave();
            done
        }
        Pending::CancelDelayedPayment {
            player,
            delayed,
            remaining,
        } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let left = (delayed, remaining);
            let done = cancel_delayed::pay(s, t, &mut x.events, player, left, option);
            x.events.leave();
            done
        }
        Pending::UnlockingDoor {
            player,
            slot,
            door,
            remaining,
        } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let done = room::pay(s, t, &mut x.events, player, slot, door, remaining, option);
            x.events.leave();
            done
        }
        Pending::PlottingTop {
            player,
            slot,
            remaining,
        } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let done = plot_top::pay(s, t, &mut x.events, player, slot, remaining, option);
            x.events.leave();
            done
        }
        Pending::PayingToAttack { remaining } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let done = combat::attack_cost::pay(s, t, &mut x.events, remaining, option);
            x.events.leave();
            done
        }
        Pending::PayingPartsToAttack { .. } | Pending::PayingPartsToBlock { .. } => {
            act(s, &mut x.events, d.player, None);
            let done = combat::attack_parts::answer(s, t, &mut x.events, object());
            x.events.leave();
            done
        }
        Pending::ColorForLife(paying) => {
            let option = d.candidates.option(c).expect("a number");
            act(s, &mut x.events, d.player, None);
            let done = special::perform(s, t, &mut x.events, paying, option);
            x.events.leave();
            done
        }
        Pending::PayingToBlock { remaining, done } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let paid = combat::block_cost::pay(s, t, &mut x.events, remaining, done, option);
            x.events.leave();
            paid
        }
        Pending::AgreeToAttack => {
            let yes = d.candidates.option(c) == Some(Opt::Yes);
            act(s, &mut x.events, d.player, None);
            let done = combat::attack_agreement::answer(s, t, &mut x.events, yes);
            x.events.leave();
            done
        }
        Pending::AgreeToBlock { done } => {
            let yes = d.candidates.option(c) == Some(Opt::Yes);
            act(s, &mut x.events, d.player, None);
            let done = combat::block_cost::answer(s, t, &mut x.events, done, yes);
            x.events.leave();
            done
        }
        Pending::Exert { attacker } => {
            let yes = d.candidates.option(c) == Some(Opt::Yes);
            act(s, &mut x.events, d.player, None);
            let done = combat::attack_choices::answer(s, t, &mut x.events, attacker, yes);
            x.events.leave();
            done
        }
        Pending::Enlist { attacker, seen } => {
            let chosen = match d.candidates.option(c) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            };
            act(s, &mut x.events, d.player, None);
            let done =
                combat::attack_choices::enlist_answer(s, t, &mut x.events, attacker, seen, chosen);
            x.events.leave();
            done
        }
        // A turn-based action's choice, so the game's and no player's action (see CR 502.3).
        Pending::UntapOfType {
            asked,
            times,
            types,
        } => {
            let picked = match d.candidates.option(c) {
                Some(Opt::Number(n)) => Some(n),
                _ => None,
            };
            turn::untap_type::answer(s, t, x, a, (asked, times, types), picked)
        }
        Pending::KeepTapped { kept, types } => {
            let picked = match d.candidates.option(c) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            };
            turn::untap_choice::answer(s, t, x, a, (kept, types), picked)
        }
        Pending::LimitUntap { kept, picked } => {
            let Some(Opt::Object(slot)) = d.candidates.option(c) else {
                unreachable!("a permanent to untap");
            };
            turn::untap_limit::answer(s, t, x, a, kept, picked, slot)
        }
        Pending::ReplaceDestruction { ref chosen } => {
            let chosen = chosen.clone();
            let option = d.candidates.option(c);
            sba::replaced::answer(s, t, &mut x.events, chosen.as_slice(), option)
        }
        Pending::CommandZone { chosen } => {
            let slot = d.about.sole().expect("the commander asked about");
            let yes = d.candidates.option(c) == Some(Opt::Yes);
            act(s, &mut x.events, d.player, None);
            let done = crate::zones::command::answer(s, t, &mut x.events, chosen, slot, yes);
            x.events.leave();
            done
        }
        Pending::ChooseProtector { battle } => {
            act(s, &mut x.events, d.player, None);
            let done = combat::battles::answer(s, battle, d.candidates.option(c));
            x.events.leave();
            done
        }
        Pending::ChooseSector { creature } => {
            act(s, &mut x.events, d.player, None);
            let done = sba::sectors::answer(s, creature, d.candidates.option(c));
            x.events.leave();
            done
        }
        Pending::EnterPayingLife {
            slot, face, chosen, ..
        } => {
            s.settle_question();
            let asked = Asked {
                pay_life: d.candidates.option(c) == Some(Opt::Yes),
                ..Asked::new(face)
            };
            act(s, &mut x.events, d.player, None);
            let done = match chosen {
                Some(chosen) => enter_answered(s, t, &mut x.events, slot, Some(chosen), asked),
                None => enter_or_choose(s, t, &mut x.events, slot, asked),
            };
            x.events.leave();
            done
        }
        Pending::EnterPaying {
            slot,
            face,
            pay_life,
            picked,
            copied,
        } => {
            s.settle_question();
            let answer = (d.candidates.option(c), d.candidates.object(c));
            act(s, &mut x.events, d.player, None);
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            let done = answer_paying(s, t, &mut x.events, slot, asked, picked, answer);
            x.events.leave();
            done
        }
        Pending::EnterCopying {
            slot,
            face,
            pay_life,
        } => {
            s.settle_question();
            let copied = match d.candidates.option(c) {
                Some(Opt::Object(copied)) => Some(copied),
                _ => None,
            };
            act(s, &mut x.events, d.player, None);
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            let done = enter_as(s, t, &mut x.events, slot, asked);
            x.events.leave();
            done
        }
        Pending::ManaColor { slot, ability } => {
            s.settle_question();
            act(s, &mut x.events, d.player, None);
            let source = s.permanent_at(slot).expect("the mana source asked about");
            let done =
                mana::activate_chosen(s, t, &mut x.events, source, ability, d.candidates.option(c));
            x.events.leave();
            done
        }
        Pending::ManaPrice {
            slot,
            ability,
            remaining,
            x: announced,
        } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let left = (remaining, announced);
            let done = mana::pay_mana_price(s, t, &mut x.events, slot, ability, left, option);
            x.events.leave();
            done
        }
        Pending::Outlet {
            slot,
            ability,
            paid,
        } => {
            s.settle_question();
            act(s, &mut x.events, d.player, None);
            let source = s.permanent_at(slot).expect("the outlet asked about");
            let done = mana::answer_outlet(
                s,
                t,
                &mut x.events,
                source,
                ability,
                paid,
                d.candidates.option(c),
                d.candidates.object(c),
            );
            x.events.leave();
            done
        }
        Pending::ManaType(choice) => {
            s.settle_question();
            act(s, &mut x.events, d.player, None);
            let chosen =
                mana::choose_mana_type(s, t, &mut x.events, choice, d.candidates.option(c));
            x.events.leave();
            chosen
        }
        Pending::EnterChoosing {
            slot,
            face,
            page,
            pay_life,
            copied,
        } => {
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            // "Another card" on a page with a later one opens that page.
            let more = match choosing_page(s, t, slot, page, asked) {
                Ok((_, more)) => more,
                Err(full) => return Some(Err(full)),
            };
            let another = d.candidates.option(c) == Some(Opt::Number(L::Count::from(ANOTHER)));
            s.settle_question();
            act(s, &mut x.events, d.player, None);
            if another && more {
                s.ask(Pending::EnterChoosing {
                    slot,
                    face,
                    page: page + 1,
                    pay_life,
                    copied,
                });
                x.events.leave();
                return Some(Ok(()));
            }
            let done = match c {
                Choice::Index(i) => match u8::try_from(i) {
                    Ok(i) => enter_chosen(s, t, &mut x.events, slot, (page, i), asked),
                    Err(_) => Err(Full::here()),
                },
                Choice::Number(_) => Err(Full::here()),
            };
            x.events.leave();
            done
        }
        // The other question of a mulligan, keep or mulligan, has a kind of its own.
        Pending::Mulligans if d.kind == DecisionKind::ChooseObject => {
            let card = s
                .card_in(s.object_ref(object()), Hand)
                .expect("a card in hand");
            start::put_on_bottom(s, t, x, a, d.player, card)
        }
        Pending::Discard(_) => turn::cleanup_discard(s, t, &mut x.events, object()),
        Pending::LegendRule { mut kept } => {
            kept.insert(object());
            if sba::unresolved_legends(s, t, kept).is_some() {
                s.ask(Pending::LegendRule { kept });
                Ok(())
            } else {
                sba::apply_legend_rule(s, t, &mut x.events, kept)
            }
        }
        Pending::OrderEntered { group } => arrival_timestamps::pick(s, group, object()),
        Pending::ArrangePiles { group } => piles::pick(s, group, object()),
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::DeclareAttackers { .. }
        | Pending::DeclareBlockers { .. }
        | Pending::CombatDamage { .. }
        | Pending::ExactCombatDamage(_) => return None,
    })
}
