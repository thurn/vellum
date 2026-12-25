// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Resolve {4}{W}
//! Enchantment
//!
//! When this enchantment enters, you may search your library and/or graveyard for a card named
//! Gideon, Martial Paragon, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread a1c18c9223c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsResolve
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Gideon, Martial Paragon"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ))
        .joined(&[vellum_card::Join::And, vellum_card::Join::And]),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
