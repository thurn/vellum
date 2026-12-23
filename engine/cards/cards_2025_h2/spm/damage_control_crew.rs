// Generated from the card store by `just card header`: notes go below the end marker.
//! Damage Control Crew {3}{G}
//! Creature — Human Citizen, 3/3
//!
//! When this creature enters, choose one —
//! • Repair — Return target card with mana value 4 or greater from your graveyard to your hand.
//! • Impound — Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DamageControlCrew
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    mana_value_at_least(4),
                    yours(),
                ]))],
            )
            .costed(ManaCost::NONE, Some("Repair")),
            Mode::new(
                &exile(target()),
                &[TargetSpec::permanent(Filter::Types(
                    Types::ARTIFACT.union(Types::ENCHANTMENT),
                ))],
            )
            .costed(ManaCost::NONE, Some("Impound")),
        ])),
    ])
    .card();
