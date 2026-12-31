//! An attack whose creatures another player chose
//! ([`vellum_card::Governed::ChooseAttackers`]): the active player is asked whether they pay what it
//! costs, before any attacker taps.
//!
//! The other player chooses only which creatures attack, and nothing makes the active player pay a
//! cost to attack (see [CR 508.1d]): "If a creature can't attack unless a player pays a cost, that
//! player is not required to pay that cost". A refused declaration is taken back and made again, and the
//! next one has to cost less. An attack that costs nothing is never refused, so a creature that can
//! attack something for free still can, and then attacks that. Nothing of it is remembered: a creature has attacked this
//! turn only once the declaration stands ([`note_all`]).
//!
//! Every function here but [`possible`] is reached only in a game with a card that says it.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. The combat module declares the rules of declaring attackers.

use vellum_card::{ManaCost, Prompt, Purpose};
use vellum_kernel::UnsignedNumber;

use super::attack_cost;
use super::shared_attack::{self, after, attackers_of, attacking_player};
use super::{attack_parts, defenders, departed, finish};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game has another player choose which creatures attack.
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::ChooseAttackers).is_empty()
}

/// Asks the active player whether they pay for the attack just chosen, if another player chose it
/// and it costs something. Returns whether it asked. Where teams share their turns, each active player
/// is asked about their own part once it is declared, those of `done` having declared theirs, so that
/// a refusal takes back nothing of a teammate's.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    done: PlayerSet,
) -> Result<bool, Full> {
    let player = after(s, done);
    if defenders::attack_chooser_of(s, t, player) == player || !costs(s, t, player)? {
        return Ok(false);
    }
    s.ask(Pending::AgreeToAttack { done });
    Ok(true)
}

/// Whether the attackers that `player` declared cost them anything, mana or not.
fn costs<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<bool, Full> {
    let attackers = attackers_of(s, player);
    Ok(!attack_cost::total(s, t, attackers)?.is_zero()
        || attack_cost::life_owed(s, t, attackers)? > 0
        || attackers.any(|slot| attack_parts::owes(s, t, slot)))
}

/// Has the turn remember each of `attackers` as declared, in battlefield order.
#[cold]
#[inline(never)]
pub(super) fn note_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if attackers.contains(slot)
            && let Some(attacker) = s.permanent_at(slot)
        {
            finish::note_declared(s, t, sink, attacker)?;
        }
    }
    Ok(())
}

/// The question of [`Pending::AgreeToAttack`]: whether the active player pays the total cost to
/// attack with the creatures chosen for them. What is not mana is said by the attackers the question
/// is about.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(s: &State<L>, t: &GameTable) -> Result<Decision<L>, Full> {
    let player = attacking_player(s);
    let attackers = attackers_of(s, player);
    let cost = attack_cost::total(s, t, attackers)?;
    let life = attack_cost::life_owed(s, t, attackers)?;
    let prompt = if cost.is_zero() && life > 0 {
        Prompt::new(Purpose::UnlessPaysLife).count(u16::try_from(life).unwrap_or(u16::MAX))
    } else if cost.is_zero() {
        Prompt::new(Purpose::May)
    } else {
        Prompt::new(Purpose::MayPay).cost(cost.map_generic(UnsignedNumber::to_u8_saturating))
    };
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    Ok(Decision::options(player, DecisionKind::YesNo, options, prompt).about(attackers))
}

/// Answers [`Pending::AgreeToAttack`]. With `yes` the attack stands and is paid for. Otherwise the
/// declaration is illegal, so it is taken back and made again (see [CR 508.1]): "If at any point
/// during the declaration of attackers, the active player is unable to comply with any of the steps
/// listed below, the declaration is illegal; the game returns to the moment before the declaration".
///
/// The next attack proposed costs less mana, less life and fewer permanents than the largest number
/// of the three in the one refused, so the refusals end with an attack that is free or paid for.
///
/// [CR 508.1]: https://yawgatog.com/resources/magic-rules/#R5081
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    yes: bool,
) -> Result<(), Full> {
    let mut done = shared_attack::done(s);
    let player = after(s, done);
    s.settle_question();
    if yes {
        done.insert(player);
        return shared_attack::declare_next(s, t, sink, done);
    }
    let attackers = attackers_of(s, player);
    let mana = mana_owed(attack_cost::total(s, t, attackers)?);
    let permanents =
        u8::try_from(attack_parts::count_owed(s, t, player, attackers)).unwrap_or(u8::MAX);
    let life = attack_cost::life_owed(s, t, attackers)?;
    let life = u8::try_from(life).unwrap_or(u8::MAX);
    departed::withdraw(s, attackers);
    layers::refresh(s, t, sink)?;
    s.ask(Pending::DeclareAttackers {
        attacker: None,
        done,
        most: mana.max(permanents).max(life).saturating_sub(1),
    });
    Ok(())
}

/// The mana value of `total`, what an attack costs, as far as [`Pending::DeclareAttackers`] counts.
pub(super) fn mana_owed<M: UnsignedNumber>(total: ManaCost<M>) -> u8 {
    total
        .map_generic(UnsignedNumber::to_u8_saturating)
        .mana_value()
}
