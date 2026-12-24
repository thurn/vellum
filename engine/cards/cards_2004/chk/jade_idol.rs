// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Idol {4}
//! Artifact
//!
//! Whenever you cast a Spirit or Arcane spell, this artifact becomes a 4/4 Spirit artifact creature
//! until end of turn.
// End of the generated card header.
// Provisional (unread 97204ef563cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeIdol
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            Modification::SetSubtype(Subtype::Spirit),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
