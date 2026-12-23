// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Condemned {B}{B}
//! Creature — Vampire Horror, 2/2
//!
//! Discard a card: Vampires you control get +1/+1 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 92ee595151ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkCondemned
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .once_each_turn()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
