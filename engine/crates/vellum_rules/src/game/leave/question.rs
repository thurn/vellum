//! The question that is open as a player leaves a game that goes on without them. It may name
//! an object that left with them, or ask the player who left.
//!
//! [`Before`] reads what is needed of the question while the player's objects are still there,
//! and [`settle`] goes on from it once they are gone:
//!
//! - a question about an object that left, or a choice only the player who left could make, is
//!   closed, and the game goes on to what follows it;
//! - a question that another player can still answer stays open, without the options that left;
//! - a paused resolution or step runs again from its start ([`State::forget_answers`]), which
//!   `engine::concede` does, as it needs the scratch copy of the state.
//!
//! Implements: none. The parent module declares the rules of leaving the game.

use vellum_card::Types;

use crate::casting::color_for_life::special;
use crate::casting::land::Asked;
use crate::decision::Decision;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, ContinuousEffect, DelayedTrigger, Pending, State, Zone};
use crate::table::{Capability, GameTable};
use crate::{casting, combat, continuous, engine, game, mana, sba, turn, zones};

/// What the open question was about, read before the player's objects leave.
pub(super) struct Before<L: Layout> {
    /// The spell or ability being cast or resolved, on top of the stack, leaves too.
    top_leaves: bool,
    /// The player being asked to declare blockers, pay a cost, choose what untaps, discard in the
    /// cleanup step, or choose their own action.
    asked: Option<Seat>,
    /// Whether every permanent `asked` controls stays.
    kept: bool,
    /// The question of a casting, which only a casting that goes on is compared with.
    casting: Option<Decision<L>>,
    /// The delayed ability a player is paying to stop.
    stopped: Option<DelayedTrigger<L>>,
    /// The mark of the continuous effect a player is paying to end.
    ending: Option<ContinuousEffect<L>>,
}

impl<L: Layout> Before<L> {
    /// Reads the open question before `player` leaves.
    pub(super) fn read(
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        player: Seat,
    ) -> Result<Before<L>, Full> {
        // A mana ability paused at a replacement effect's choice has changed nothing yet: its
        // player is back at the question they activated it from.
        if let Pending::ManaAction(action) = s.pending() {
            let question = action.start.pending();
            if question == Pending::None {
                s.settle_question();
            } else {
                s.ask(question);
            }
        }
        combat::pass_over(s, t, player);
        decline_before_the_game(s, t, sink, player)?;
        let asked = match *s.pending() {
            Pending::Casting(c) => Some(c.player),
            Pending::CompanionPayment { player, .. }
            | Pending::CancelDelayedPayment { player, .. }
            | Pending::EndEffectPayment { player, .. }
            | Pending::UnlockingDoor { player, .. }
            | Pending::PlottingTop { player, .. }
            | Pending::PlayingUnder { player, .. } => Some(player),
            Pending::ManaType(choice) => Some(choice.player),
            Pending::Discard(_) => turn::cleanup_discarder(s, t).map(|(player, _)| player),
            Pending::KeepTapped { teammate, .. }
            | Pending::LimitUntap { teammate, .. }
            | Pending::UntapOfType { teammate, .. } => Some(teammate.unwrap_or(s.turn().active())),
            Pending::ColorForLife(ref paying) => Some(special::payer(s, t, paying)),
            Pending::DeclareAttackers { .. }
            | Pending::AgreeToAttack { .. }
            | Pending::PayingToAttack { .. }
            | Pending::PayingPartsToAttack { .. } => Some(combat::attacking_player(s)),
            Pending::DeclareBlockers { .. }
            | Pending::PayingToBlock { .. }
            | Pending::PayingPartsToBlock { .. }
            | Pending::AgreeToBlock { .. } => combat::blocking_player(s),
            Pending::TurningFaceUp { slot, .. } | Pending::ManaColor { slot, .. } => {
                Some(s.controller(slot))
            }
            Pending::Outlet { slot, .. } | Pending::ManaPrice { slot, .. } => {
                Some(crate::mana::payer(s, t, slot))
            }
            Pending::None
            | Pending::PlayOrDraw { .. }
            | Pending::Mulligans
            | Pending::LegendRule { .. }
            | Pending::EnterPayingLife { .. }
            | Pending::CombatDamage { .. }
            | Pending::Resolving(_)
            | Pending::StepActions(_)
            | Pending::OrderEntered { .. }
            | Pending::EnterChoosing { .. }
            | Pending::TurnStart(_)
            | Pending::ReplacingLoss(_)
            | Pending::Returning(_)
            | Pending::PlayingLand { .. }
            | Pending::ApplyingLegendRule { .. }
            | Pending::ExactCombatDamage(_)
            | Pending::Companion { .. }
            | Pending::CommanderColor { .. }
            | Pending::ExileBeforeShuffle { .. }
            | Pending::ArrangePiles { .. }
            | Pending::EnterPaying { .. }
            | Pending::EnterCopying { .. }
            | Pending::ManaAction(_)
            | Pending::CommandZone { .. }
            | Pending::Exert { .. }
            | Pending::ReplaceDestruction { .. }
            | Pending::ChooseSector { .. }
            | Pending::ChooseProtector { .. }
            | Pending::Enlist { .. } => None,
        };
        let casting = if let Pending::Casting(c) = *s.pending()
            && c.player != player
        {
            Some(casting::decision(s, t, sink, &c)?)
        } else {
            None
        };
        Ok(Before {
            top_leaves: s.stack().last().is_some_and(|entry| {
                let spell = entry.spell();
                entry.controller() == player
                    || spell.is_some_and(|spell| s.object(spell.slot).owner() == Some(player))
            }),
            asked,
            kept: !s.battlefield().iter().any(|&slot| {
                s.object(slot).owner() == Some(player) && Some(s.controller(slot)) == asked
            }),
            casting,
            stopped: game::cancel_delayed::being_stopped(s),
            ending: game::end_effect::being_ended(s),
        })
    }
}

/// Declines what `player`, who is leaving, is being asked before the opening hands are drawn: a
/// companion, the color of their commander, or the cards they drafted. The next player is asked.
fn decline_before_the_game<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    if matches!(*s.pending(), Pending::Companion { chooser } if chooser == player) {
        game::companion::answer(s, t, sink, player, None)?;
    }
    if let Pending::CommanderColor { slot } = *s.pending()
        && s.controller(slot) == player
    {
        game::commander_color::answer(s, t, sink, slot, None)?;
    }
    if let Pending::ExileBeforeShuffle {
        player: asked,
        card,
        asks,
    } = *s.pending()
        && asked == player
    {
        game::before_shuffle::answer(s, t, sink, (player, card, asks), None)?;
    }
    Ok(())
}

/// Goes on from the question that was open as a player left, now that their objects are gone
/// and the layers are fresh.
///
/// - The cleanup discard ends once the active player's hand is within its maximum size, as the
///   empty hand of an active player who left is. The cleanup step goes on without them (see
///   [CR 800.4j]): "If a player leaves the game during their turn, that turn continues to its
///   completion without an active player."
/// - The legend rule applies once no group is without a permanent chosen to stay.
/// - A spell or ability that left the stack is no longer cast, and no longer resolves. As after
///   any resolution, the active player then has priority (see CR 117.3b).
///
/// [CR 800.4j]: https://yawgatog.com/resources/magic-rules/#R8004j
#[allow(
    clippy::match_same_arms,
    reason = "one arm for each question, whose order follows the comments"
)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    before: &Before<L>,
) -> Result<(), Full> {
    if combat::in_combat(s.turn().step()) {
        combat::prune(s, t, sink)?;
    }
    let active = s.turn().active();
    let asked_left = before
        .asked
        .is_some_and(|player| !s.players().contains(player));
    match s.pending().clone() {
        // CR 800.4h: "If a rule requires a player who has left the game to make a choice, the
        // next player in turn order makes that choice."
        Pending::PlayOrDraw { chooser } if !s.players().contains(chooser) => {
            let next = s.next_player(chooser);
            s.ask(Pending::PlayOrDraw { chooser: next });
            Ok(())
        }
        // The questions go on with the teammate after the one who left. With every permanent asked
        // about, the question left open has one answer, which nobody is shown.
        Pending::KeepTapped { kept, .. }
        | Pending::LimitUntap { kept, .. }
        | Pending::UntapOfType { kept, .. }
            if asked_left && s.shares_turns() =>
        {
            s.ask(Pending::UntapOfType {
                asked: s.in_zone(Zone::Battlefield),
                times: 0,
                types: Types::NONE,
                kept,
                teammate: before.asked,
            });
            Ok(())
        }
        // Who is asked follows from who is still in the game, or no option can have left.
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::Companion { .. }
        | Pending::CommanderColor { .. }
        | Pending::ExileBeforeShuffle { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::UntapOfType { .. } => Ok(()),
        // The state-based action that asked runs again before any player gets priority. It gives
        // the battle the only opponent left, asks again about several, or finds that the battle
        // left too (see CR 704.5x). It finds the permanents with lethal damage again too, and
        // asks about those that are left (see CR 704.5g).
        // An unassigned creature that is left is asked about again (see CR 704.5u).
        Pending::ChooseProtector { .. }
        | Pending::ChooseSector { .. }
        | Pending::ReplaceDestruction { .. } => {
            s.settle_question();
            Ok(())
        }
        Pending::Discard(count) => {
            let discarder = before.asked.unwrap_or(active);
            if turn::over_maximum(s, t, discarder) == 0 {
                return turn::finish_discards(s, t, sink, discarder, count);
            }
            Ok(())
        }
        Pending::LegendRule { kept } => {
            if sba::unresolved_legends(s, t, kept).is_none() {
                if sba::moves::may_ask_moving(s, t, sink)? {
                    return crate::turn::paused_step::start_legend_rule(s, t, sink, kept);
                }
                return sba::apply_legend_rule(s, t, sink, kept);
            }
            Ok(())
        }
        Pending::OrderEntered { group } => {
            continuous::arrival_timestamps::settle(s, group);
            Ok(())
        }
        Pending::ArrangePiles { group } => {
            zones::piles::settle(s, group);
            Ok(())
        }
        Pending::CommandZone { chosen } => zones::command::settle(s, t, sink, chosen),
        Pending::DeclareAttackers { attacker, .. } => {
            combat::settle_attack(s, t, sink, attacker, asked_left)
        }
        Pending::AgreeToAttack { .. } => combat::settle_attack_agreement(s, t, sink, asked_left),
        Pending::Exert { attacker } | Pending::Enlist { attacker, .. } => {
            combat::settle_choice(s, t, sink, attacker)
        }
        Pending::PayingToAttack { .. }
        | Pending::PayingPartsToAttack { .. }
        | Pending::ColorForLife(ColorForLife::Attacking { .. }) => {
            combat::settle_payment(s, t, sink, asked_left)
        }
        Pending::PayingToBlock { remaining, done }
        | Pending::ColorForLife(ColorForLife::Blocking {
            cost: remaining,
            done,
            ..
        }) => combat::settle_block_payment(s, t, sink, remaining, done, asked_left),
        Pending::PayingPartsToBlock { done, .. } => {
            combat::attack_parts::blocks::settle(s, t, sink, done, asked_left)
        }
        Pending::AgreeToBlock { done } => {
            combat::settle_block_agreement(s, t, sink, done, asked_left)
        }
        Pending::DeclareBlockers {
            blocker,
            done,
            most,
        } => {
            // What a player who left refused to pay for limits nobody else.
            let most = if asked_left { u8::MAX } else { most };
            combat::settle_blocks(s, t, sink, blocker.zip(before.asked), done, most)
        }
        Pending::CombatDamage { done, lethal, .. } => {
            combat::settle_damage(s, t, sink, done, lethal.as_slice())
        }
        Pending::ExactCombatDamage(dividing) => {
            combat::settle_exact(s, t, sink, dividing.done, dividing.shares.as_slice())
        }
        Pending::Casting(c) => {
            if before.top_leaves {
                s.commit_cast_raised();
                s.settle_question();
                return Ok(());
            }
            casting::settle_departed(s, t, sink, &c, before.casting.as_ref(), before.kept)
        }
        Pending::Resolving(_) => {
            if before.top_leaves {
                s.settle_question();
                // What the resolution opened stays in its deck.
                s.forget_attraction_decks();
                s.give_priority(active);
            } else {
                s.forget_answers();
            }
            Ok(())
        }
        Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::ApplyingLegendRule { .. }
        | Pending::Returning(_) => {
            s.forget_answers();
            Ok(())
        }
        // A land moving in a paused run goes on for its player, if they are still here.
        Pending::PlayingLand { slot, .. } => {
            if !s.players().contains(active) || s.object(slot).zone() == Zone::Nowhere {
                s.settle_question();
            } else {
                s.forget_answers();
            }
            Ok(())
        }
        // The land being played is still where it was played from.
        Pending::EnterPayingLife { slot, .. }
        | Pending::EnterPaying { slot, .. }
        | Pending::EnterChoosing { slot, .. }
        | Pending::EnterCopying { slot, .. }
            if !s.players().contains(active) || s.object(slot).zone() == Zone::Nowhere =>
        {
            s.settle_question();
            Ok(())
        }
        // The card it copies left with its owner, or what let it copy may have ended with
        // them, so what it asks is asked again from the start.
        Pending::EnterPaying {
            slot,
            face,
            pay_life,
            copied,
            ..
        }
        | Pending::EnterChoosing {
            slot,
            face,
            pay_life,
            copied,
            ..
        } if t.can(Capability::CopiesToEnter)
            || copied.is_some_and(|copied| s.object(copied).zone() == Zone::Nowhere) =>
        {
            s.settle_question();
            let asked = Asked {
                pay_life,
                ..Asked::new(face)
            };
            casting::land::enter_or_choose(s, t, sink, slot, asked)
        }
        Pending::EnterPaying {
            slot,
            face,
            pay_life,
            copied,
            ..
        } => {
            s.settle_question();
            let asked = Asked {
                face,
                pay_life,
                copied,
            };
            casting::land::enter_as(s, t, sink, slot, asked)
        }
        // Fewer cards may be left to copy, or none.
        Pending::EnterCopying {
            slot,
            face,
            pay_life,
        } => {
            s.settle_question();
            let asked = Asked {
                pay_life,
                ..Asked::new(face)
            };
            casting::land::enter_or_choose(s, t, sink, slot, asked)
        }
        Pending::EnterPayingLife { .. } | Pending::EnterChoosing { .. } => Ok(()),
        // The mana ability is resolving: its player adds the mana even if its source left.
        Pending::ManaType(_) => {
            if asked_left {
                s.settle_question();
            }
            Ok(())
        }
        Pending::ManaColor { slot, ability }
        | Pending::ManaPrice { slot, ability, .. }
        | Pending::ColorForLife(ColorForLife::Price { slot, ability, .. })
        | Pending::Outlet { slot, ability, .. } => close_unless(
            s,
            t,
            sink,
            before.kept && !asked_left && mana::keeps_own_ability(s, t, slot, ability),
        ),
        Pending::TurningFaceUp { slot, .. }
        | Pending::UnlockingDoor { slot, .. }
        | Pending::ColorForLife(
            ColorForLife::FacingUp { slot, .. } | ColorForLife::Unlocking { slot, .. },
        ) => {
            let stays = s.object(slot).zone() == Zone::Battlefield;
            close_unless(s, t, sink, before.kept && !asked_left && stays)
        }
        Pending::PlottingTop { slot, .. }
        | Pending::ColorForLife(ColorForLife::Plotting { slot, .. }) => {
            let stays = s.object(slot).zone() == Zone::Library;
            close_unless(s, t, sink, before.kept && !asked_left && stays)
        }
        Pending::PlayingUnder { slot, .. } => {
            let stays = matches!(s.object(slot).zone(), Zone::Graveyard | Zone::Library);
            close_unless(s, t, sink, before.kept && !asked_left && stays)
        }
        Pending::CompanionPayment { .. } => close_unless(s, t, sink, before.kept && !asked_left),
        Pending::CancelDelayedPayment { .. } => {
            let waits = (before.stopped)
                .is_some_and(|stopped| game::cancel_delayed::follow(s, t, &stopped));
            close_unless(s, t, sink, before.kept && !asked_left && waits)
        }
        Pending::EndEffectPayment { .. } => {
            let lasts = (before.ending).is_some_and(|mark| game::end_effect::follow(s, &mark));
            close_unless(s, t, sink, before.kept && !asked_left && lasts)
        }
        Pending::ManaAction(_) => unreachable!("replaced by the question it began from"),
    }
}

/// Keeps the open question of a player's own action if it `goes_on` and still has an answer.
/// Otherwise the action is not taken, and its player has priority as before.
fn close_unless<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    goes_on: bool,
) -> Result<(), Full> {
    if !goes_on || engine::decision(s, t, sink)?.is_empty() {
        s.settle_question();
    }
    Ok(())
}
