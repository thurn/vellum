// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapwork Cohort {4}
//! Artifact Creature — Soldier, 3/1
//!
//! When this creature enters, create a 1/1 colorless Soldier artifact creature token.
//! Unearth {2}{W} ({2}{W}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 82691a85ae22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scrapwork Cohort
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::ScrapworkCohort
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
        Ability::unearth(mana("{2}{W}"), 2),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&SOLDIER]);
