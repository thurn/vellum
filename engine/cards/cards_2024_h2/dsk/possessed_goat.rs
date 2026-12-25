// Generated from the card store by `just card header`: notes go below the end marker.
//! Possessed Goat {W}
//! Creature — Goat, 1/1
//!
//! {3}, Discard a card: Put three +1/+1 counters on this creature and it becomes a black Demon in
//! addition to its other colors and types. Activate only once.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PossessedGoat
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::discard(Filter::Any)]))
            .activate_only_once()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 3),
                modify(
                    this(),
                    &[
                        Modification::AddColors(Colors::BLACK),
                        Modification::AddSubtype(Subtype::Demon),
                    ],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
