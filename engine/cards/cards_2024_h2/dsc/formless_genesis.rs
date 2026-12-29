// Generated from the card store by `just card header`: notes go below the end marker.
//! Formless Genesis {2}{G}
//! Kindred Sorcery — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Create an X/X colorless Shapeshifter creature token with changeling and deathtouch, where X is
//! the number of land cards in your graveyard.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;
static SHAPESHIFTER: CardDef = unprinted_token(
    "Shapeshifter Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::every(Types::CREATURE).union(Subtypes::of(&[Subtype::Shapeshifter])),
    Colors::NONE,
    Some((0, 0)),
)
.keywords(Keywords::CHANGELING.union(Keywords::DEATHTOUCH))
.abilities(&[Ability::sized_by_x()])
.card();
static SIZED_SHAPESHIFTER: SizedTokens = SizedTokens {
    player: you(),
    token: &SHAPESHIFTER,
    count: Amount::Fixed(1),
    size: Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::LAND),
    )),
};

pub static CARD: CardDef = Printed::FormlessGenesis
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_SHAPESHIFTER))])
    .casting(&[CastingOption::Retrace])
    .card()
    .creating(&[&SHAPESHIFTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
