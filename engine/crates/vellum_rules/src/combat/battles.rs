//! Battles (see [CR 310](https://yawgatog.com/resources/magic-rules/#R310)): their defense
//! counters, their protectors, attacks on them, damage to them and their state-based actions.
//! Only a game whose table has [`Capability::Battles`] comes here.
//!
//! Implements: CR 310.4b, CR 310.6, CR 310.7, CR 310.8, CR 310.9a, CR 310.9b, CR 310.11, CR 310.12a, CR 704.5v, CR 704.5w, CR 704.5x, CR 704.5y

use vellum_card::ChosenKind;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, Subtype, Types};
use crate::decision::{Decision, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue};
use crate::replacement;
use crate::replacement::event::{Recipient, Sink};
use crate::state::{AttackTarget, CounterKind, ObjectRef, StackEntry, State};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Whether the permanent in `slot` is a Siege now.
#[inline]
fn is_siege<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.subtypes()
        .has(Subtype::Siege)
        .of(s.derived(slot).subtypes)
}

/// The players who may protect the battle in `slot`: the opponents of a Siege's controller,
/// and only its controller for any other battle, as [CR 310.9a] says: "As a battle enters the
/// battlefield, its controller chooses a player to be its protector. Which players may be
/// chosen as its protector are determined by its battle type (see rule 310.12). If it has no
/// battle types, only its controller can be its protector." And [CR 310.12a]: "As a Siege
/// enters the battlefield, its controller must choose its protector from among their opponents.
/// Only an opponent of a Siege's controller can be its protector." The only battle type is
/// Siege.
///
/// [CR 310.9a]: https://yawgatog.com/resources/magic-rules/#R3109a
/// [CR 310.12a]: https://yawgatog.com/resources/magic-rules/#R31012a
fn protectors<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> PlayerSet {
    let controller = s.controller(slot);
    if is_siege(s, t, slot) {
        s.opponents_of(controller)
    } else {
        PlayerSet::only(controller)
    }
}

/// The question that asks the controller of the battle in `slot` which of several players
/// protects it (see CR 310.9a and CR 310.12a). Only a Siege has several, the opponents of its
/// controller.
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Decision<L>, Full> {
    debug_assert!(is_siege(s, t, slot), "only a Siege has several protectors");
    let about = Bitboard::single(slot);
    let decision = catalog::player_decision(s, s.controller(slot), ChosenKind::Opponent, about)?;
    Ok(decision.expect("several opponents to choose among"))
}

/// Answers [`Pending::ChooseProtector`]: the player `opt` names protects the battle in `slot`.
///
/// [`Pending::ChooseProtector`]: crate::state::Pending::ChooseProtector
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    opt: Option<Opt<L>>,
) -> Result<(), Full> {
    s.settle_question();
    protect(s, slot, opt)
}

/// Makes the player `opt` names the protector of the battle in `slot`.
fn protect<L: Layout>(s: &mut State<L>, slot: L::Slot, opt: Option<Opt<L>>) -> Result<(), Full> {
    let Some(Opt::Player(player)) = opt else {
        unreachable!("an answer among the players offered")
    };
    s.set_protector(slot, player)
}

/// Whether a battle may enter during the resolution of `entry` whose controller has several
/// players to choose its protector from, so that the resolution runs where it can pause
/// ([`crate::replacement::resolution_may_ask`]): the resolving permanent spell is a battle, or
/// the body, `ability`, may put a permanent onto the battlefield. In a game of two there is
/// never a choice.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a permanent spell has one printed face on the stack, the face it enters with"
)]
pub(crate) fn protector_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: Option<&Ability>,
) -> bool {
    s.players().count() > 2
        && match ability {
            Some(ability) => ability.may_enter_permanent(),
            None => entry
                .spell()
                .is_none_or(|spell| s.copiable(spell.slot).face(t).types.contains(Types::BATTLE)),
        }
}

/// Gives each battle of `arrived`, just put onto the battlefield, its protector, before any
/// trigger or other rule reads it (see CR 310.9a and CR 310.12a). Its controller chooses
/// among several through `sink`'s record of answers. Where the run cannot stop for the
/// question, as when a state-based action returns the battle, it is left with no protector
/// and the state-based action of [CR 704.5x] asks before any player gets priority. One with no
/// player who can protect it is put into its owner's graveyard by the same action.
///
/// [CR 704.5x]: https://yawgatog.com/resources/magic-rules/#R7045x
#[cold]
#[inline(never)]
pub(crate) fn protect_arrivals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    arrived: &[L::Slot],
) -> Result<(), Full> {
    for &slot in arrived {
        if s.permanent_at(slot).is_none() || !s.derived(slot).types.contains(Types::BATTLE) {
            continue;
        }
        let players = protectors(s, t, slot);
        if let Some(player) = players.sole() {
            s.set_protector(slot, player)?;
        } else if !players.is_empty() && sink.asking.is_open() {
            let question = decision(s, t, slot)?;
            let choice = replacement::answer(s, sink, &question)?;
            protect(s, slot, question.candidates.option(choice))?;
        }
    }
    Ok(())
}

/// Appends to `list` each battle a creature of the active player can attack, as [CR 310.9b]
/// says: "A battle's protector can never attack it. A battle can be attacked by any attacking player
/// for whom its protector is a defending player. Notably, a Siege battle can be attacked by
/// its own controller."
///
/// [CR 310.9b]: https://yawgatog.com/resources/magic-rules/#R3109b
#[cold]
#[inline(never)]
pub(crate) fn push_attackable<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if attackable(s, slot) {
        list.push(Opt::Defender(Some(slot)))?;
    }
    Ok(())
}

/// Whether the active player may attack the battle in `slot`: its protector is a defending
/// player other than them (CR 310.9b).
pub(crate) fn attackable<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    s.protector(slot)
        .is_some_and(|p| p != s.turn().active() && s.defending_players().contains(p))
}

/// What attacking the permanent in `slot`, a candidate of [`Opt::Defender`], attacks: a
/// battle while it is one, and otherwise a planeswalker.
#[inline]
pub(crate) fn attacked<L: Layout>(s: &State<L>, slot: L::Slot) -> AttackTarget<L> {
    if s.derived(slot).types.contains(Types::BATTLE) {
        AttackTarget::Battle(slot)
    } else {
        AttackTarget::Planeswalker(slot)
    }
}

/// Whether a battle attacked by a creature has left combat (see [CR 506.4]): "A permanent is
/// removed from combat if ... its controller or protector changes, ... if it's a battle that's
/// being attacked and stops being a battle". A two-player game has one defending player, so a
/// battle whose protector or controller changed has a protector that is no longer one.
///
/// A protector who left the game has not changed, so the battle goes on being attacked.
///
/// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
#[cold]
#[inline(never)]
pub(crate) fn left_combat<L: Layout>(s: &State<L>, battle: L::Slot) -> bool {
    !s.derived(battle).types.contains(Types::BATTLE)
        || !s.protector(battle).is_some_and(|protector| {
            s.defending_players().contains(protector) || !s.players().contains(protector)
        })
}

/// Removes as many defense counters from the battle `to` as the damage it was just dealt (see
/// [CR 120.3h]): "Damage dealt to a battle causes that many defense counters to be removed from
/// that battle." And [CR 310.6]: "Damage dealt to a battle results in that many defense
/// counters being removed from it." They are removed through the counter rules, whose event
/// a Siege's intrinsic ability hears ([`crate::card::Ability::siege`]). A permanent that is a
/// battle and a creature has the damage marked as well, and a planeswalker loses loyalty too.
///
/// [CR 120.3h]: https://yawgatog.com/resources/magic-rules/#R1203h
/// [CR 310.6]: https://yawgatog.com/resources/magic-rules/#R3106
#[cold]
#[inline(never)]
pub(crate) fn damaged<L: Layout>(
    game: &mut Game<'_, L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let Recipient::Permanent(r) = to else {
        return Ok(());
    };
    let Some(battle) = game.state.permanent(r) else {
        return Ok(());
    };
    if !game
        .state
        .derived(battle.slot())
        .types
        .contains(Types::BATTLE)
    {
        return Ok(());
    }
    crate::zones::counters::remove(game, battle, CounterKind::Defense, amount, None)
}

/// Gives a battle entering as `face` its defense counters in `counters`, which replacements of
/// counters may then change as they do a planeswalker's loyalty, as [CR 310.4b] says: "A battle has the intrinsic
/// ability “This permanent enters with a number of defense counters on it equal to its printed
/// defense number.” This ability creates a replacement effect (see rule 614.1c)." Its defense on
/// the battlefield is then the number of them (see [CR 310.4c]): "The defense of a battle on
/// the battlefield is equal to the number of defense counters on it."
///
/// [CR 310.4b]: https://yawgatog.com/resources/magic-rules/#R3104b
/// [CR 310.4c]: https://yawgatog.com/resources/magic-rules/#R3104c
#[inline]
pub(crate) fn defense_entering<L: Layout>(
    face: &crate::card::Face,
    entry: &mut crate::replacement::event::Entry<L>,
) -> Result<(), crate::fixed::Full> {
    if let Some(defense) = face.defense
        && face.types.contains(Types::BATTLE)
    {
        entry.enters_with(CounterKind::Defense, L::Count::from(defense))?;
    }
    Ok(())
}

/// Whether the permanent `battle` is the source of a triggered ability that has triggered but
/// not yet left the stack: one waiting to be put on the stack, or one on it.
fn source_of_trigger<L: Layout>(s: &State<L>, battle: ObjectRef<L>) -> bool {
    s.triggers()
        .iter()
        .any(|trigger| trigger.of.source == Some(battle))
        || s.stack().iter().any(|entry| {
            matches!(entry.item, crate::state::StackItem::Triggered { .. })
                && entry.source() == Some(battle)
        })
}

/// The battles the state-based actions put into their owners' graveyards, added to
/// `graveyard`. A battle that needs a protector and has one candidate gets them at once. The
/// first other one, in turn order of the battles' controllers (see CR 101.4), is returned for
/// its controller to be asked ([`decision`]).
///
/// [CR 310.7] says: "If a Siege battle's defense is 0 and it isn't the source of an ability
/// which has triggered but not yet left the stack, it's put into its owner's graveyard. (This is
/// a state-based action. See rule 704.)"
///
/// [CR 310.8] says: "If a non-Siege battle's defense is 0, it's put into its owner's graveyard.
/// (This is a state-based action. See rule 704.)"
///
/// [CR 310.11] says: "If a battle that isn't being attacked has no player designated as its
/// protector, or its protector is a player who can't be its protector, its controller chooses
/// an appropriate player to be its protector. If no player can be chosen this way, the battle
/// is put into its owner's graveyard. This is a state-based action (see rule 704)."
///
/// [CR 704.5v] says: "If a Siege battle has defense 0 and it isn't the source of an ability that has
/// triggered but not yet left the stack, it's put into its owner's graveyard."
///
/// [CR 704.5w] says: "If a non-Siege battle has defense 0, it's put into its owner's graveyard."
///
/// [CR 704.5x] says: "If a battle has no player in the game designated as its protector and no
/// attacking creatures are currently attacking that battle, that battle's controller chooses an
/// appropriate player to be its protector based on its battle type. If the battle has no
/// battle type, its controller must be chosen. If no player can be chosen this way, the battle
/// is put into its owner's graveyard."
///
/// [CR 704.5y] says: "If a battle's protector is a player who can't be its protector, that battle's
/// controller chooses an appropriate player to become its protector. If no player can be
/// chosen this way, the battle is put into its owner's graveyard."
///
/// [CR 310.7]: https://yawgatog.com/resources/magic-rules/#R3107
/// [CR 310.8]: https://yawgatog.com/resources/magic-rules/#R3108
/// [CR 310.11]: https://yawgatog.com/resources/magic-rules/#R31011
/// [CR 704.5v]: https://yawgatog.com/resources/magic-rules/#R7045v
/// [CR 704.5w]: https://yawgatog.com/resources/magic-rules/#R7045w
/// [CR 704.5x]: https://yawgatog.com/resources/magic-rules/#R7045x
/// [CR 704.5y]: https://yawgatog.com/resources/magic-rules/#R7045y
#[cold]
#[inline(never)]
pub(crate) fn state_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    graveyard: &mut Bitboard<L::Slot>,
) -> Result<Option<L::Slot>, Full> {
    let mut asking: Bitboard<L::Slot> = Bitboard::EMPTY;
    let mut i = 0;
    while let Some(&slot) = s.battlefield().get(i) {
        i += 1;
        if !s.derived(slot).types.contains(Types::BATTLE) {
            continue;
        }
        if s.counters_of(slot, CounterKind::Defense).is_zero()
            && !(is_siege(s, t, slot) && source_of_trigger(s, s.object_ref(slot)))
        {
            graveyard.insert(slot);
            continue;
        }
        let protector = s.protector(slot);
        let attacked = s.battlefield().iter().any(|&attacker| {
            s.object(attacker).attack_target() == Some(AttackTarget::Battle(slot))
        });
        // A protector who left the game is no "player in the game designated as its
        // protector", so an attacked battle keeps them until the attack is over (CR 704.5x).
        let players = protectors(s, t, slot);
        let needs = match protector.filter(|&player| s.players().contains(player)) {
            None => !attacked,
            Some(player) => !players.contains(player),
        };
        if !needs {
            continue;
        }
        if let Some(player) = players.sole() {
            s.set_protector(slot, player)?;
        } else if players.is_empty() {
            graveyard.insert(slot);
        } else {
            asking.insert(slot);
        }
    }
    if asking.is_empty() {
        return Ok(None);
    }
    Ok(s.players_in_turn_order(s.players()).find_map(|player| {
        s.battlefield()
            .iter()
            .copied()
            .find(|&slot| asking.contains(slot) && s.controller(slot) == player)
    }))
}
