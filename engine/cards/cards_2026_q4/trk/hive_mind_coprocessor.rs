// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive Mind Coprocessor {4}{B}
//! Artifact Creature — Borg, 4/4
//!
//! Artifact creatures you control have "Whenever this creature deals combat damage to a player, you
//! may pay 1 life. If you do, draw a card."
// End of the generated card header.
// Provisional (unread ed3a0a3eb25b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiveMindCoprocessor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
