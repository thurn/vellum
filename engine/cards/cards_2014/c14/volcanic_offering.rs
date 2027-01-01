// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Offering {4}{R}
//! Instant
//!
//! Destroy target nonbasic land you don't control and target nonbasic land of an opponent's choice
//! you don't control.
//! Volcanic Offering deals 7 damage to target creature you don't control and 7 damage to target
//! creature of an opponent's choice you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nonbasic land you don't control".
const LAND: Filter = Filter::All(&[nonbasic_land(), Filter::Not(&yours())]);
/// "Creature you don't control".
const CREATURE: Filter = Filter::All(&[creature(), Filter::Not(&yours())]);

/// The same creature may be both targets, and is then dealt 14 damage at once.
pub static CARD: CardDef = Printed::VolcanicOffering
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(LAND),
            TargetSpec::permanent_of_opponents_choice(LAND),
            TargetSpec::permanent(CREATURE),
            TargetSpec::permanent_of_opponents_choice(CREATURE),
        ])
        .effect(&sequence(&[
            destroy(Objects::And(&target(), &nth_target(1))),
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Permanents(nth_target(2)), Amount::Fixed(7)),
                    (Recipients::Permanents(nth_target(3)), Amount::Fixed(7)),
                ],
            }),
        ]))])
    .card();
