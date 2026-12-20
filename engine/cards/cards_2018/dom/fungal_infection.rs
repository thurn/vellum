// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Infection {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft d9e1c9c3c297: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fungal Infection
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FungalInfection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &SAPROLING, 1),
        ]))])
    .card()
    .creating(&[&SAPROLING]);
