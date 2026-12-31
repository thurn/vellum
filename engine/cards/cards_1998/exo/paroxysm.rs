// Generated from the card store by `just card header`: notes go below the end marker.
//! Paroxysm {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, that player reveals the top
//! card of their library. If that card is a land card, destroy that creature. Otherwise, it gets
//! +3/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Paroxysm
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            reveal(top_of_library(&Players::ThatPlayer, 1)),
            Effect::If {
                condition: Condition::Is(those(), Filter::Types(Types::LAND)),
                then: &destroy(Objects::AttachedTo),
                otherwise: Some(&modify(
                    Objects::AttachedTo,
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                )),
            },
        ])),
    ])
    .card();
