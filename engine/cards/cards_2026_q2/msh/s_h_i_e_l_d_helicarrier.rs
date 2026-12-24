// Generated from the card store by `just card header`: notes go below the end marker.
//! S.H.I.E.L.D. Helicarrier {4}
//! Artifact — Vehicle, 4/5
//!
//! Flying
//! When this Vehicle enters, create two 1/1 white Soldier creature tokens.
//! Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 025548adc102, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: S.H.I.E.L.D. Helicarrier
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SHIELDHelicarrier
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 2)),
        Ability::crew(6),
    ])
    .card()
    .creating(&[&SOLDIER]);
