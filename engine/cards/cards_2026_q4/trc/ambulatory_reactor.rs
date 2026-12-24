// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambulatory Reactor {3}{U}
//! Artifact Creature — Borg, 2/5
//!
//! Artifact creatures you control have "{T}: Add {C}. Spend this mana only to cast an artifact
//! spell or activate an ability of an artifact source."
// End of the generated card header.
// Provisional (unread 8f7f6084cfd9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbulatoryReactor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
    ])
    .card();
