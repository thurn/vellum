// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostile Desert
//! Land — Desert
//!
//! {T}: Add {C}.
//! {2}, Exile a land card from your graveyard: This land becomes a 3/4 Elemental creature until end
//! of turn. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostileDesert
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::LAND),
            )],
        ))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
