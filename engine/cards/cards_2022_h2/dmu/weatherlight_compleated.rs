// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherlight Compleated {2}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Flying
//! As long as Weatherlight Compleated has four or more phyresis counters on it, it's a Phyrexian
//! creature in addition to its other types.
//! Whenever a creature you control dies, put a phyresis counter on Weatherlight Compleated. Then
//! draw a card if it has seven or more phyresis counters on it. If it doesn't, scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PHYRESIS: Amount = Amount::Counters(Objects::This, CounterKind::Phyresis);

pub static CARD: CardDef = Printed::WeatherlightCompleated
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                PHYRESIS,
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[
                Modification::AddSubtype(Subtype::Phyrexian),
                Modification::AddTypes(Types::CREATURE),
            ],
        }),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Phyresis, 1),
            if_else(
                Condition::Compare(PHYRESIS, Comparison::AtLeast, Amount::Fixed(7)),
                &draw(you(), 1),
                &scry(you(), 1),
            ),
        ])),
    ])
    .card();
