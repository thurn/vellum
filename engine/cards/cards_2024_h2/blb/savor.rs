// Generated from the card store by `just card header`: notes go below the end marker.
//! Savor {1}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. Create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Phase draft a31a91ab7def: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::Savor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &FOOD, 1),
        ]))])
    .card()
    .creating(&[&FOOD]);
