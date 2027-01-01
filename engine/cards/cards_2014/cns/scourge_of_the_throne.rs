// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of the Throne {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! Whenever this creature attacks for the first time each turn, if it's attacking the player with
//! the most life or tied for most life, untap all attacking creatures. After this phase, there is
//! an additional combat phase.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it's attacking the player with the most life or tied for most life."
const ATTACKS_THE_MOST_LIFE: Condition =
    Condition::Is(this(), Filter::AttackingPlayer(&Players::MostLife));

pub static CARD: CardDef = Printed::ScourgeOfTheThrone
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::DETHRONE,
        whenever_attacks(&sequence(&[
            Effect::Untap(permanents(Filter::All(&[creature(), Filter::Attacking]))),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ]))
        .first_time_each_turn()
        .only_if(&ATTACKS_THE_MOST_LIFE),
    ])
    .card();
