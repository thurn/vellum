// Generated from the card store by `just card header`: notes go below the end marker.
//! Baki's Curse {2}{U}{U}
//! Sorcery
//!
//! Baki's Curse deals 2 damage to each creature for each Aura attached to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURAS: Amount = Amount::AttachedToRecipient(&Filter::Subtype(Subtype::Aura));

pub static CARD: CardDef = Printed::BakisCurse
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageToEach {
            to: permanents(Filter::Types(Types::CREATURE)),
            amount: Amount::Times(2, &AURAS),
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
