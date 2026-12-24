// Generated from the card store by `just card header`: notes go below the end marker.
//! Aberrant {X}{1}{G}
//! Creature — Tyranid Mutant, 0/0
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Trample
//! Heavy Power Hammer — Whenever this creature deals combat damage to a player, destroy target
//! artifact or enchantment that player controls.
// End of the generated card header.
// Provisional (unread de8867da05c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aberrant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(2, "Heavy Power Hammer")])
    .card();
