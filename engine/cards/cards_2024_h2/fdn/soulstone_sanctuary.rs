// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulstone Sanctuary
//! Land
//!
//! {T}: Add {C}.
//! {4}: This land becomes a 3/3 creature with vigilance and all creature types. It's still a land.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulstoneSanctuary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(ManaCost::generic(4))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddEveryCreatureType,
            ],
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
