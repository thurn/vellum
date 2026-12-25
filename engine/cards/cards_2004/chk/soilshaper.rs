// Generated from the card store by `just card header`: notes go below the end marker.
//! Soilshaper {1}{G}
//! Creature — Spirit, 1/1
//!
//! Whenever you cast a Spirit or Arcane spell, target land becomes a 3/3 creature until end of
//! turn. It's still a land.
// End of the generated card header.
// Provisional (unread d7a544e34194, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soilshaper
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&sequence(&[
        modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
            ],
            Duration::EndOfTurn,
        ),
        modify(
            target(),
            &[Modification::AddTypes(Types::LAND)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
