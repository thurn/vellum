//! "The number of opponents being attacked", a poisoned player being attacked, and an opponent who
//! isn't.

use crate::effect::build::{creature, exists, permanents, yours};
use crate::{Amount, Comparison, Condition, CounterKind, Filter, Players};

/// A player is being attacked, read with that player as "you": some creature is attacking them now.
/// One that attacks only a planeswalker they control or a battle they protect is not attacking them
/// (see CR 508.1b).
pub const IS_BEING_ATTACKED: Condition =
    exists(&permanents(Filter::AttackingPlayer(&Players::You)));

/// "Each opponent attacking that player", said by an ability that triggered as that player was
/// attacked: one who controls a creature that is attacking them as the ability resolves. One whose
/// creatures attack only a planeswalker of theirs, or have left combat, is not attacking them. The
/// five Curses of Commander 2017, such as Curse of Opulence.
pub const OPPONENTS_ATTACKING_THAT_PLAYER: Players = Players::Who(
    &Players::EachOpponent,
    &exists(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::AttackingPlayer(&Players::ThatPlayer),
    ]))),
);

/// "The number of opponents being attacked", as Dimir Strandcatcher says, and "for each opponent
/// being attacked". Each such opponent counts once, however many creatures attack them. It is read
/// as the ability resolves (see CR 608.2h), so an opponent who has left the game by then, or whose
/// attackers have all left combat, is not counted.
pub const OPPONENTS_BEING_ATTACKED: Amount =
    Amount::PlayersWho(Players::EachOpponent, &IS_BEING_ATTACKED);

/// "For each opponent you're attacking": [`OPPONENTS_BEING_ATTACKED`] on your own turn, and none on
/// another player's ([CR 508.6]): "A player is “attacking [a player]” if the first player controls a
/// creature that is attacking the second player." Only the active player's creatures attack (see
/// CR 508.1a), and a creature that another player gains control of is removed from combat (see CR
/// 506.4). So an opponent whom a third player attacks is not counted. Astral Confrontation.
///
/// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
pub const OPPONENTS_YOU_ARE_ATTACKING: Amount = Amount::If {
    condition: &Condition::TurnOf(Players::You),
    then: &OPPONENTS_BEING_ATTACKED,
    otherwise: &Amount::Fixed(0),
};

/// "For each player being attacked": [`OPPONENTS_BEING_ATTACKED`], of every player. Apothecary
/// White.
pub const PLAYERS_BEING_ATTACKED: Amount =
    Amount::PlayersWho(Players::EachPlayer, &IS_BEING_ATTACKED);

/// "One or more players being attacked are poisoned": [`IS_BEING_ATTACKED`] of a player who has a
/// poison counter. A creature that attacks only a poisoned player's planeswalker doesn't count. As
/// an intervening "if" it is read again as the ability resolves (see CR 603.4). Norn's Decree.
pub const A_POISONED_PLAYER_IS_ATTACKED: Condition = Condition::Compare(
    Amount::PlayersWho(
        Players::EachPlayer,
        &Condition::All(&[
            IS_BEING_ATTACKED,
            Condition::Compare(
                Amount::PlayerCounters(Players::You, CounterKind::Poison),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// "If that player has another opponent who isn't being attacked", of a trigger on that player
/// attacking you: a player other than you and the attacking player whom no creature attacks, though
/// one may attack a planeswalker they control. As an intervening "if" it is read again as the
/// ability resolves (see CR 603.4), and an opponent who has left the game by then doesn't count.
/// Suppressor Skyguard.
pub const THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT: Condition = Condition::Compare(
    Amount::PlayersWho(
        Players::EachOpponent,
        &Condition::All(&[
            Condition::Not(&IS_BEING_ATTACKED),
            Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
        ]),
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
