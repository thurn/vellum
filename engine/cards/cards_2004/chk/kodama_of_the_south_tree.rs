// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama of the South Tree {2}{G}{G}
//! Legendary Creature — Spirit, 4/4
//!
//! Whenever you cast a Spirit or Arcane spell, each other creature you control gets +1/+1 and gains
//! trample until end of turn.
// End of the generated card header.
// Provisional (unread 4f0cff1a837d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KodamaOfTheSouthTree
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
