// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Commander {2}{W}{W}
//! Creature — Human Rebel, 2/4
//!
//! {6}, {T}: Search your library for a Rebel permanent card with mana value 5 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 9902b5a0a236, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianCommander
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(5)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
