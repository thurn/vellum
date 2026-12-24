// Generated from the card store by `just card header`: notes go below the end marker.
//! World-Weary {3}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -4/-4.
//! Basic landcycling {1}{B} ({1}{B}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 37e55f21d397, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldWeary
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-4, -4)],
        }),
        Ability::typecycling(
            mana("{1}{B}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
