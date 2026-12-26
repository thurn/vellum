// Generated from the card store by `just card header`: notes go below the end marker.
//! Faceless Haven
//! Snow Land
//!
//! {T}: Add {C}.
//! {S}{S}{S}: This land becomes a 4/3 creature with vigilance and all creature types until end of
//! turn. It's still a land. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FacelessHaven
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{S}{S}{S}"))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddEveryCreatureType,
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
