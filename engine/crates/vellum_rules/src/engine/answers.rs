//! Carrying out the answer to a question that a rules machine asked: a cast under way, a payment, a
//! mulligan, or a choice that an effect or the rules wait for.
//!
//! Implements: none. The modules that ask each question declare their rules.

use crate::casting::land::{
    Asked, answer_choosing, answer_paying, ask_counters_or_enter, enter_as, enter_or_choose,
};
use crate::decision::{Answers, Choice, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::{
    before_shuffle, cancel_delayed, commander_color, companion, end_effect, plot_top, start,
};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::objects::room;
use crate::scratch::Scratch;
use crate::state::{EntryAnswers, Pending, State};
use crate::table::GameTable;
use crate::turn::paused_step;
use crate::{
    casting, combat, continuous::arrival_timestamps, mana, objects::face_down, sba, stack::resolve,
    turn, zones::piles,
};
use vellum_card::{Castings, FaceIx};
use vellum_kernel::reference::Hand;

use super::act;

/// Answers a question of the casting machine, a paused resolution, if one is open, or one of the rules' own questions that a general kind asks: the
/// pending state says which question it is, where the kind says only the form of its answer.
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
        | Pending::Returning(_)
        | Pending::PlayingLand { .. }
        | Pending::ApplyingLegendRule { .. } => {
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
        Pending::ExileBeforeShuffle { player, card, asks } => {
            let option = d.candidates.option(c);
            act(s, &mut x.events, d.player, None);
            let done = before_shuffle::answer(s, t, &mut x.events, (player, card, asks), option);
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
        Pending::EndEffectPayment {
            player,
            effect,
            remaining,
        } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let left = (effect, remaining);
            let done = end_effect::pay(s, t, &mut x.events, player, left, option);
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
        Pending::PlayingUnder {
            player,
            slot,
            face,
            costs,
        } => {
            let option = d.candidates.option(c);
            play_under(s, t, x, d.player, (player, slot, face, costs), option)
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
        Pending::PayingToAttack { remaining, .. } => {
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
        Pending::PayingToBlock { remaining, done } => {
            let option = d.candidates.option(c).expect("a payment");
            act(s, &mut x.events, d.player, None);
            let paid = combat::block_cost::pay(s, t, &mut x.events, remaining, done, option);
            x.events.leave();
            paid
        }
        Pending::AgreeToAttack { .. } => {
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
            kept,
            teammate,
        } => {
            let picked = match d.candidates.option(c) {
                Some(Opt::Number(n)) => Some(n),
                _ => None,
            };
            turn::untap_type::answer(s, t, x, a, (asked, times, types), (kept, teammate), picked)
        }
        Pending::KeepTapped {
            kept,
            types,
            teammate,
        } => {
            let picked = match d.candidates.option(c) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            };
            turn::untap_choice::answer(s, t, x, a, (kept, types, teammate), picked)
        }
        Pending::LimitUntap {
            kept,
            picked,
            teammate,
        } => {
            let Some(Opt::Object(slot)) = d.candidates.option(c) else {
                unreachable!("a permanent to untap");
            };
            turn::untap_limit::answer(s, t, x, a, (kept, picked, teammate), slot)
        }
        Pending::ReplaceDestruction { ref chosen } => {
            let chosen = chosen.clone();
            let option = d.candidates.option(c);
            sba::replaced::answer(s, t, &mut x.events, chosen.as_slice(), option)
        }
        Pending::CommandZone { chosen } => {
            let slot = s
                .unstacked(d.about)
                .sole()
                .expect("the commander asked about");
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
                Some(chosen) => {
                    let answers = EntryAnswers {
                        chosen: Some(chosen),
                        ..EntryAnswers::default()
                    };
                    ask_counters_or_enter(s, t, &mut x.events, slot, asked, answers)
                }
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
        ref asked @ (Pending::ManaColor { .. }
        | Pending::ManaPrice { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ColorForLife(_)) => {
            let asked = asked.clone();
            act(s, &mut x.events, d.player, None);
            let done = mana::question::answer(s, t, &mut x.events, &asked, d, c);
            x.events.leave();
            done.expect("a question of a mana ability")
        }
        Pending::EnterChoosing {
            slot,
            face,
            page,
            pay_life,
            copied,
            counters,
        } => {
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            s.settle_question();
            act(s, &mut x.events, d.player, None);
            let chosen = (d.candidates.option(c), c);
            let done = answer_choosing(s, t, &mut x.events, slot, (page, counters), asked, chosen);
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
                sba::moves::may_ask_moving(s, t, &mut x.events).and_then(|asks| {
                    if asks {
                        paused_step::apply_legend_rule(s, t, x, a, kept)
                    } else {
                        sba::apply_legend_rule(s, t, &mut x.events, kept)
                    }
                })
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

/// Plays the card of [`Pending::PlayingUnder`], whose player and values are `played`, under the
/// permission that `decider` picked with `option`.
#[cold]
#[inline(never)]
fn play_under<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    decider: Seat,
    (player, slot, face, costs): (Seat, L::Slot, FaceIx, Option<Castings>),
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let chosen = if let Some(Opt::Object(permitter)) = option {
        Some(permitter)
    } else {
        None
    };
    s.settle_question();
    let taken = costs.map(|costs| Opt::cast(slot, face, costs));
    act(s, &mut x.events, decider, taken);
    let card = (slot, face, costs);
    let done = casting::answer_which(s, t, &mut x.events, player, card, chosen);
    x.events.leave();
    done
}
