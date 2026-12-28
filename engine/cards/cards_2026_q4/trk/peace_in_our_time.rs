// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace in Our Time {3}{W}
//! Enchantment
//!
//! At the beginning of combat on each player's turn, that player may draw a card. If they do, they
//! can't attack this turn and you put a peace counter on this enchantment.
//! At the beginning of your upkeep, if this enchantment has twelve or more peace counters on it,
//! you win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "They can't attack this turn." Only the player whose turn it is can attack during it, so a
/// ban on every player's creatures until the turn ends is a ban on theirs.
static NO_ATTACKS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Attack(permanents(creature())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::PeaceInOurTime
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            may(that_player(), &draw(that_player(), 1)),
            if_then(
                if_you_do(),
                &sequence(&[
                    change_rule(&NO_ATTACKS, Duration::EndOfTurn),
                    add_counters(this(), CounterKind::Peace, 1),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Peace),
                Comparison::AtLeast,
                Amount::Fixed(12),
            ))
            .effect(&win_game(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
