// Generated from the card store by `just card header`: notes go below the end marker.
//! Horncaller's Chant {7}{G}
//! Sorcery
//!
//! Create a 4/4 green Rhino creature token with trample, then populate. (Create a token that's a
//! copy of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Horncaller's Chant
static RHINO: CardDef = Token::RhinoToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::HorncallersChant
    .abilities(
        &[Ability::spell().effect(&sequence(&[create_tokens(you(), &RHINO, 1), populate()]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&RHINO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::HorncallersChant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Horncaller's Chant populates the Rhino it just made")
                .hand(P0, &[CARD_NAME])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .actions(&[ME.casts(CARD_NAME), Resolve, ME.controls("Rhino Token", 2)]),
        ];
}
