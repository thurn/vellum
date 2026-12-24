// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Spinner {2}{U}
//! Artifact Creature — Human Wizard, 2/1
//!
//! Whenever you cast a spell with mana value 4 or greater, create a 1/1 colorless Thopter artifact
//! creature token with flying.
// End of the generated card header.
// Provisional (unread d19645a3572e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Etherium Spinner
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EtheriumSpinner
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(4)) },
    )
    .effect(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
