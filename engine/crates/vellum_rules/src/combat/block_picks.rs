//! Declaring blockers one pick at a time: the question of the next blocker and of the attacker it
//! blocks, and the answers to both.
//!
//! Implements: none. The combat module declares the rules of blocking.

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose};
use crate::continuous::{layers, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, Sink};
use crate::state::{Pending, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::Permanent;

use super::{
    banding, blocking_player, blocks, can_block, defenders, eligible_blockers, finish_blocks,
    requirements,
};

/// The declare blockers step's turn-based action begins ([CR 509.1]): "First, the defending player
/// declares blockers. This turn-based action doesn't use the stack." With more than one
/// defending player, the first who can block declares first (see CR 802.4).
///
/// [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
///
/// With no player able to declare a blocker, the declaration is complete at once, so an
/// "attacks and isn't blocked" ability of each attacker triggers then (see CR 509.3g).
pub(crate) fn begin_blockers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let first = defenders::next_blocking_player(s, t, PlayerSet::NOBODY);
    if let Some((_, done)) = first {
        s.ask(Pending::DeclareBlockers {
            blocker: None,
            done,
            most: u8::MAX,
        });
    }
    // No attacker is unblocked while the question is open, and each is from now on without one.
    s.unblocked_changed();
    layers::refresh(s, t, sink)?;
    if first.is_none() && t.listens_anywhere().hears(EventKind::Blocked) {
        blocks::raise_blocked_pairs(s, t)?;
    }
    Ok(())
}

/// The next pick of the block declaration: a creature or done, or, for the creature just
/// chosen, the attacker it blocks. Evasion prunes both. If the game has extra
/// blocking restrictions or requirements, each pick must leave a legal completion
/// that obeys the most requirements (see CR 509.1b, see CR 509.1c). The blocks are the defending
/// player's whoever chooses them ([`defenders::chooser`]).
pub fn block_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: Option<L::Slot>,
) -> Result<Decision<L>, Full> {
    if let Some(blocker) = blocker {
        let player = s.controller(blocker);
        let candidates = if t.can(Capability::CombatRequirements) {
            requirements::block_targets(s, t, blocker)?
        } else {
            let legal = s
                .battlefield()
                .iter()
                .copied()
                .filter(|&a| can_block(s, t, blocker, a));
            let attackers = if rule_change::multiple_blocks_possible(t) {
                legal.filter(|&a| !s.object(blocker).blocks(a)).collect()
            } else {
                legal.collect()
            };
            collapse(s, attackers)
        };
        return Ok(Decision {
            player,
            decider: defenders::chooser(s, t, player),
            kind: DecisionKind::BlockTarget,
            candidates: Candidates::Objects(candidates),
            // The creature just chosen is the one being aimed.
            prompt: Prompt::new(Purpose::Block).part(Part::Aim),
            about: Bitboard::single(blocker),
            filter: None,
        });
    }
    let player = blocking_player(s).expect("a block declaration has a defending player");
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if t.can(Capability::CombatRequirements) {
        requirements::block_options(s, t, player, &mut list)?;
    } else {
        list.push(Opt::Done)?;
        let able = eligible_blockers(s, t, player).collect();
        Candidates::<L>::extend_options(&mut list, collapse(s, able), |out, slot| {
            out.push(Opt::Block(slot))
        })?;
    }
    Ok(Decision {
        player,
        decider: defenders::chooser(s, t, player),
        kind: DecisionKind::Blocker,
        candidates: Candidates::Options(list),
        prompt: Prompt::new(Purpose::Block),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Chooses the next blocker or finishes the declaration ([CR 509.1a]):
/// "The defending player chooses which creatures they control, if any, will block."
///
/// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
pub fn choose_blocker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    option: Opt<L>,
) -> Result<(), Full> {
    match option {
        Opt::Block(slot) => {
            let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            block_with(s, s.permanent_at(slot).expect("a declared blocker"));
            Ok(())
        }
        Opt::Pass
        | Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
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
        | Opt::Lethal(_)
        | Opt::Cast { .. }
        | Opt::Activate { .. }
        | Opt::Mana { .. }
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::TurnFaceUp(_)
        | Opt::Unlock { .. }
        | Opt::PlotTop(_)
        | Opt::Lock { .. }
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. }
        | Opt::Companion => finish_blocks(s, t, sink),
    }
}

/// Declares a blocker, whose attacker is the next pick.
///
/// [CR 509.1g](https://yawgatog.com/resources/magic-rules/#R5091g): "Each chosen creature still
/// controlled by the defending player becomes a blocking creature."
fn block_with<L: Layout>(s: &mut State<L>, blocker: Permanent<L>) {
    if !s.object(blocker.slot()).is_blocking() {
        s.declare_blocker(blocker);
    }
    s.ask(Pending::DeclareBlockers {
        blocker: Some(blocker.slot()),
        done: defenders::done(s),
        most: defenders::most(s),
    });
}

/// Has the blocker just declared block `attacker`.
///
/// [CR 509.1h](https://yawgatog.com/resources/magic-rules/#R5091h): "An attacking creature with one
/// or more creatures declared as blockers for it becomes a blocked creature". It becomes blocked as
/// soon as its first blocker is chosen, so a blocked and an unblocked attacker are never offered as
/// interchangeable to the next blocker.
pub fn block_attacker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
) -> Result<(), Full> {
    let Pending::DeclareBlockers {
        blocker: Some(blocker),
        done,
        most,
    } = *s.pending()
    else {
        unreachable!("a block target without a blocker");
    };
    let attacker = crate::zones::tokens::stack::split_one(s, sink, attacker)?;
    let blocker = s.permanent_at(blocker).expect("a declared blocker");
    let attacker = s.permanent_at(attacker).expect("a declared attacker");
    s.block(blocker, attacker)?;
    if t.can(Capability::Banding) && !t.can(Capability::CombatRequirements) {
        banding::spread_block(s, blocker, attacker)?;
    }
    // The next creature may block unasked, before the engine's loop refreshes: a static ability
    // of "creatures blocking this creature" applies from this block on.
    layers::refresh(s, t, sink)?;
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most,
    });
    Ok(())
}
