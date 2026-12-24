// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Guardian {2}{W}{W}
//! Creature — Spirit, 2/3
//!
//! As long as this creature is untapped, noncreature artifacts have shroud. (They can't be the
//! targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread 7227032d708f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralGuardian
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ])),
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
