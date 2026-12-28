// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate to the Aether {6}
//! Artifact
//!
//! At the beginning of each player's upkeep, that player reveals the top card of their library. If
//! it's an artifact, creature, enchantment, or land card, the player may put it onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GateToTheAether
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                reveal(top_of_library(&that_player(), 1)),
                if_then(
                    Condition::Is(
                        those(),
                        Filter::Types(
                            Types::ARTIFACT
                                .union(Types::CREATURE)
                                .union(Types::ENCHANTMENT)
                                .union(Types::LAND),
                        ),
                    ),
                    &may(
                        that_player(),
                        &put_onto_battlefield(&PutOnto {
                            objects: those(),
                            under: None,
                            tapped: false,
                            linked: false,
                            attacking: None,
                            counters: &[],
                            changed: &[],
                            attacking_if: None,
                            counters_if: None,
                        }),
                    ),
                ),
            ]),
        ),
    ])
    .card();
