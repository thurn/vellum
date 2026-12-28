// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenured Tethermage {1}{R}{G}
//! Creature — Human Artificer, 1/1
//!
//! When this creature enters, you may sacrifice a land. If you do, create two tapped Heartwood
//! tokens. (They're red and green artifacts with "{T}: Add {R} or {G}.")
//! Tap two untapped artifacts you control: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::TenuredTethermage
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
            ),
            if_then(Condition::Did, &create_tapped_tokens(you(), &HEARTWOOD, 2)),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card()
    .creating(&[&HEARTWOOD]);
