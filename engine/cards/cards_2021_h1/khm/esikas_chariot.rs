// Generated from the card store by `just card header`: notes go below the end marker.
//! Esika's Chariot {3}{G}
//! Legendary Artifact — Vehicle, 4/4
//!
//! When Esika's Chariot enters, create two 2/2 green Cat creature tokens.
//! Whenever Esika's Chariot attacks, create a token that's a copy of target token you control.
//! Crew 4
// End of the generated card header.
// Provisional (unread e4e4ddeec991, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Esika's Chariot
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::EsikasChariot
    .abilities(&[
        when_enters(&create_tokens(you(), &CAT, 2)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Token]),
            ))
            .effect(&create_copy(you(), target())),
        Ability::crew(4),
    ])
    .card()
    .creating(&[&CAT]);
