// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Varmints {3}{G}
//! Sorcery
//!
//! Create X 2/1 green Varmint creature tokens, where X is the number of creature cards in your
//! graveyard.
//! Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rise of the Varmints
static VARMINT: CardDef = Token::VarmintToken.card();

pub static CARD: CardDef = Printed::RiseOfTheVarmints
    .abilities(&[
        Ability::spell().where_x().effect(&create_tokens_arriving(
            you(),
            &VARMINT,
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Arrival::NONE,
        )),
        Ability::plot(mana("{2}{G}")),
    ])
    .card()
    .creating(&[&VARMINT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
