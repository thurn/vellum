// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordered Migration {3}{W}{U}
//! Sorcery
//!
//! Domain — Create a 1/1 blue Bird creature token with flying for each basic land type among lands
//! you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ordered Migration
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OrderedMigration
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &BIRD,
        Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ),
        Arrival::NONE,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
