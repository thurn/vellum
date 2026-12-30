// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of Llanowar {3}{G}
//! Enchantment
//!
//! If a basic land you control is tapped for mana, it produces mana of a color of your choice
//! instead of any other type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfLlanowar
    .abilities(&[Ability::mana_change(&ManaChange::ReplaceWithChosen {
        tapped: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Whose(&Players::You),
        ]),
        amount: ChosenManaAmount::Same,
    })])
    .card();
