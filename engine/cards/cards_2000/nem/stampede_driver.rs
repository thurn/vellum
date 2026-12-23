// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampede Driver {G}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn.
// End of the generated card header.
// Phase draft 4319595d4d24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StampedeDriver
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
