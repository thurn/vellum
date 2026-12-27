// Generated from the card store by `just card header`: notes go below the end marker.
//! Snakeform {2}{G/U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and becomes a green Snake with base power
//! and toughness 1/1.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 3610dc18a022, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Snakeform
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::LoseAllAbilities,
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                    Modification::SetColors(Colors::GREEN),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Snake),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
