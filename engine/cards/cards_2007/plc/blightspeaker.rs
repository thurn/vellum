// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightspeaker {1}{B}
//! Creature — Human Rebel Cleric, 1/1
//!
//! {T}: Target player loses 1 life.
//! {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 10a5ae36b28c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blightspeaker
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(3)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
