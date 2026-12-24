// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampede Driver {G}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 4319595d4d24, rulings, ui): `just set debt` says what is left to settle.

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
