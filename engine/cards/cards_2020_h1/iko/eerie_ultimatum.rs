// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Ultimatum {W}{W}{B}{B}{B}{G}{G}
//! Sorcery
//!
//! Return any number of permanent cards with different names from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent cards from your graveyard".
const PERMANENT_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::PERMANENT),
);

pub static CARD: CardDef = Printed::EerieUltimatum
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_different_names(you(), PERMANENT_CARDS, Prompt::new(Purpose::Choose)),
        return_to_battlefield(those()),
    ]))])
    .card();
