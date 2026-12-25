// Generated from the card store by `just card header`: notes go below the end marker.
//! Rathi Assassin {2}{B}{B}
//! Creature — Phyrexian Zombie Mercenary Assassin, 2/2
//!
//! {1}{B}{B}, {T}: Destroy target tapped nonblack creature.
//! {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 4cf66e6cffc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RathiAssassin
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(3)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
