// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise from the Grave {4}{B}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control. That creature
//! is a black Zombie in addition to its other colors and types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseFromTheGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
            modify(
                those(),
                &[
                    Modification::AddColors(Colors::BLACK),
                    Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(Subtype::Zombie)),
                ],
                Duration::Indefinite,
            ),
        ]))])
    .card();
