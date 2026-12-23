// Generated from the card store by `just card header`: notes go below the end marker.
//! Lo and Li, Twin Tutors {4}{B}
//! Legendary Creature — Human Advisor, 2/2
//!
//! When Lo and Li enter, search your library for a Lesson or Noble card, reveal it, put it into
//! your hand, then shuffle.
//! Noble creatures you control and Lesson spells you control have lifelink.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoAndLiTwinTutors
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Lesson),
                Filter::Subtype(Subtype::Noble),
            ]),
            Found::RevealToHand,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Subtype(Subtype::Noble),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::InZone(Zone::Stack),
                yours(),
                Filter::Subtype(Subtype::Lesson),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();
