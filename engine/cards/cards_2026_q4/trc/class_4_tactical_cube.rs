// Generated from the card store by `just card header`: notes go below the end marker.
//! Class-4 Tactical Cube {4}
//! Artifact — Spacecraft, 4/4
//!
//! When this Spacecraft enters, create two 1/1 colorless Borg artifact creature tokens.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
//! Artifact creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Class-4 Tactical Cube
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::Class4TacticalCube
    .abilities(&[
        when_enters(&create_tokens(you(), &BORG, 2)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            creature(),
            yours(),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card()
    .creating(&[&BORG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
