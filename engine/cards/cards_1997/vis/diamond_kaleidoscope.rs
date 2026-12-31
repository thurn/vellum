// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Kaleidoscope {4}
//! Artifact
//!
//! {3}, {T}: Create a 0/1 colorless Prism artifact creature token.
//! Sacrifice a Prism token: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PRISM: CardDef = Token::PrismToken.card();

pub static CARD: CardDef = Printed::DiamondKaleidoscope
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &PRISM,
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
                Filter::Subtype(Subtype::Prism),
                Filter::Token,
            ]))]),
            ManaSet::any_color(1),
        ),
    ])
    .card()
    .creating(&[&PRISM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
