// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Resurgence {1}{G}
//! Sorcery
//!
//! Each player creates a green Elephant creature token. Those creatures have "This token's power
//! and toughness are each equal to the number of creature cards in its controller's graveyard."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards in the graveyard of the token's controller.
const DEAD_CREATURES: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

static ELEPHANT: CardDef = Token::ElephantToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&DEAD_CREATURES, &DEAD_CREATURES)],
    })])
    .card();

pub static CARD: CardDef = Printed::ElephantResurgence
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &create_tokens(that_player(), &ELEPHANT, 1),
    ))])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
