// Generated from the card store by `just card header`: notes go below the end marker.
//! Karrthus, Tyrant of Jund {4}{B}{R}{G}
//! Legendary Creature — Dragon, 7/7
//!
//! Flying, haste
//! When Karrthus enters, gain control of all Dragons, then untap all Dragons.
//! Other Dragon creatures you control have haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarrthusTyrantOfJund
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&sequence(&[
            modify(
                permanents(Filter::Subtype(Subtype::Dragon)),
                &[Modification::Control],
                Duration::Indefinite,
            ),
            Effect::Untap(permanents(Filter::Subtype(Subtype::Dragon))),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dragon),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
