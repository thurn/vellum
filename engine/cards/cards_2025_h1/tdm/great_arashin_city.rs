// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Arashin City
//! Land
//!
//! This land enters tapped unless you control a Forest or a Plains.
//! {T}: Add {B}.
//! {1}{B}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature
//! token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Great Arashin City
static SPIRIT: CardDef = Token::SpiritTokenW11.card();

pub static CARD: CardDef = Printed::GreatArashinCity
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Subtype(Subtype::Plains),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[
                CostPart::TAP,
                CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
