// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Dancer {1}{B}{B}
//! Creature — Zombie, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may put the top creature card of defending
//! player's graveyard onto the battlefield under your control. If you do, this creature assigns no
//! combat damage this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneDancer
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    objects: Objects::GraveyardTop {
                        players: &Players::DefendingPlayer,
                        filter: Filter::Types(Types::CREATURE),
                    },
                    under: Some(Players::You),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
