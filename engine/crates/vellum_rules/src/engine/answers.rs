//! Carrying out the answer to a question that a rules machine asked: a cast under way, a payment, a
//! mulligan, or a choice that an effect or the rules wait for.
//!
//! Implements: none. The modules that ask each question declare their rules.

use crate::casting::color_for_life::special;
use crate::casting::land::{
    Asked, answer_paying, choosing_page, enter_answered, enter_as, enter_chosen, enter_or_choose,
};
use crate::decision::{Answers, Choice, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::{cancel_delayed, commander_color, companion, end_effect, plot_top, start};
use crate::layout::{Layout, Queue};
use crate::objects::room;
use crate::scratch::Scratch;
use crate::state::{Pending, State};
use crate::table::GameTable;
use crate::turn::paused_step;
use crate::{
    casting, combat, continuous::arrival_timestamps, mana, objects::face_down, sba, stack::resolve,
    turn, zones::piles,
};
use vellum_kernel::chosen::ANOTHER;
use vellum_kernel::reference::Hand;

use super::act;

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
