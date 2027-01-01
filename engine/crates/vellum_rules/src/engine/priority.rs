//! What a player with priority does: takes an action of their own, or passes.
//!
//! Implements: none. The parent module declares the rules of priority.

use super::special_actions::act;
use crate::casting::land::play_land;
use crate::decision::{Answers, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::{cancel_delayed, end_effect};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::objects::{face_down, room};
use crate::scratch::Scratch;
use crate::stack::resolve;
use crate::state::{StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use crate::turn::{self, paused_step};
use crate::zones::tokens::answered;
use crate::{casting, mana};

/// Takes a priority action: passing, or an action of the player's own ([`act`]). Inlined into
/// both callers, as the engine loop's silent passes take it on every step of a rollout.
#[expect(
    clippy::inline_always,
    reason = "left to itself the compiler calls it out of line, which costs rollouts 0.2%"
)]
#[inline(always)]
pub(super) fn perform_priority<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    player: Seat,
    option: Opt<L>,
) -> Result<(), Full> {
    match option {
        Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
        | Opt::Cast { .. }
        | Opt::Activate { .. }
        | Opt::TurnFaceUp(_)
        | Opt::Unlock { .. }
        | Opt::PlotTop(_)
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. }
        | Opt::Companion
        | Opt::Mana { .. } => {
            // An action other than passing: no loop through it is one of mandatory actions
            // (see CR 104.4b).
            s.note_choice();
            act(s, &mut x.events, player, Some(option));
            let done = take_action(s, t, x, player, option);
            x.events.leave();
            done
        }
        Opt::Pass
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::Lock { .. } => pass(s, t, x, a),
    }
}

/// Takes the action `option` of `player`'s own with priority.
#[inline]
fn take_action<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    player: Seat,
    option: Opt<L>,
) -> Result<(), Full> {
    let option = answered::one_of(s, &mut x.events, DecisionKind::Priority, option)?;
    if t.can_either(Capability::CastsFromGraveyard, Capability::LibraryTop)
        && casting::ask_which(s, t, player, option)
    {
        return Ok(());
    }
    match option {
        Opt::PlayLand(slot) => play_land(s, t, &mut x.events, player, slot, None),
        Opt::PlayLandFace { slot, face } => {
            play_land(s, t, &mut x.events, player, slot, Some(face))
        }
        cast_option @ Opt::Cast { .. } => {
            casting::begin_cast(s, t, &mut x.events, player, cast_option, None, None)
        }
        Opt::Activate { slot, ability } if mana::is_instant(s, t, slot, ability) => {
            let Some(permanent) = s.permanent_at(slot) else {
                // A card in the player's graveyard whose mana ability exiles it for a price.
                return mana::begin_in_graveyard(s, t, &mut x.events, slot, ability);
            };
            mana::begin_instant(s, t, &mut x.events, permanent, ability)
        }
        Opt::Activate { slot, ability } => {
            casting::begin_activate(s, t, &mut x.events, player, slot, ability)
        }
        Opt::TurnFaceUp(slot) => {
            face_down::begin_turning_face_up(s, t, &mut x.events, player, slot)
        }
        Opt::Unlock { slot, door } => room::begin(s, t, &mut x.events, player, slot, door),
        Opt::Companion => crate::game::companion::begin(s, t, &mut x.events, player),
        Opt::CancelDelayed(at) => cancel_delayed::begin(s, t, &mut x.events, player, at),
        Opt::EndEffect(at) => end_effect::begin(s, t, &mut x.events, player, at),
        Opt::PayLifeForMana { life, color } => {
            mana::pay_life_at_priority(s, t, &mut x.events, player, life, color)
        }
        Opt::PlotTop(slot) => crate::game::plot_top::begin(s, t, &mut x.events, player, slot),
        Opt::Mana { slot, color } => {
            if let Some(permanent) = s.permanent_at(slot) {
                mana::activate_at_priority(s, t, &mut x.events, permanent, color)?;
            } else if t.can(crate::table::Capability::HandMana) {
                // A card in the player's hand whose mana ability exiles it.
                mana::activate_in_hand(s, t, &mut x.events, player, slot, color)?;
            } else {
                return Ok(());
            }
            // CR 117.3c: "If a player has priority when they ... activate an ability ...,
            // that player receives priority afterward."
            s.reset_passes();
            Ok(())
        }
        Opt::Pass
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::Lock { .. } => unreachable!("an action of the player's own"),
    }
}

/// Passes priority.
///
/// [CR 117.3d](https://yawgatog.com/resources/magic-rules/#R1173d): "If a player has priority
/// and chooses not to take any actions, that player passes. ... Then the next player in turn
/// order receives priority."
///
/// [CR 117.4](https://yawgatog.com/resources/magic-rules/#R1174): "If all players pass in
/// succession (that is, if all players pass without taking any actions in between passing),
/// the spell or ability on top of the stack resolves or, if the stack is empty, the phase or
/// step ends."
///
/// [CR 117.3b](https://yawgatog.com/resources/magic-rules/#R1173b): "The active player
/// receives priority after a spell or ability (other than a mana ability) resolves."
///
/// A player whose profile passes on identical triggers (`Profile::passes_identical_triggers`)
/// and who passes with a triggered ability on top of the stack is noted, so that they pass
/// on the same trigger again unasked ([`super::passes_silently`]).
fn pass<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    let player = s.turn().priority();
    if t.can(Capability::Assist) {
        s.forget_undone_assists();
    }
    if s.profile().passes_identical_triggers.contains(player)
        && matches!(
            s.stack().last(),
            Some(StackEntry {
                item: StackItem::Triggered { .. },
                ..
            })
        )
    {
        s.note_yield(player);
    }
    if !s.pass_priority() {
        return Ok(());
    }
    if s.stack().is_empty() {
        if crate::replacement::may_ask::<L>(t)
            || crate::combat::damage_may_ask(t)
            || crate::objects::face_down::use_may_ask(s, t)
            || crate::replacement::turn_start_may_ask(t)
            || s.limits_next_damage()
        {
            paused_step::end_step(s, t, x, a)
        } else {
            turn::end_step(s, t, &mut x.events)
        }
    } else {
        // The passes are spent: resolve the top of the stack and restart priority afresh.
        s.reset_passes();
        resolve::resolve(s, t, x, a)
    }
}
