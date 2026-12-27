// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes in the Skies {3}{W}
//! Instant
//!
//! Create a 1/1 white Bird creature token with flying, then populate. (Create a token that's a copy
//! of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Eyes in the Skies
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EyesInTheSkies
    .abilities(&[Ability::spell().effect(&sequence(&[create_tokens(you(), &BIRD, 1), populate()]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::EyesInTheSkies;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Eyes in the Skies populates the Bird it just made")
                .hand(P0, &[CARD_NAME])
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .actions(&[ME.casts(CARD_NAME), Resolve, ME.controls("Bird Token", 2)]),
        ];
}
