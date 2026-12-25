// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Overlord {4}{B}{B}{B}
//! Creature — Horror Mercenary, 7/5
//!
//! Sacrifice a creature: Regenerate this creature.
//! {6}, {T}: Search your library for a Mercenary permanent card with mana value 6 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread ab7f464e963c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranOverlord
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&regenerate(this())),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(6)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
