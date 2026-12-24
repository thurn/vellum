// Generated from the card store by `just card header`: notes go below the end marker.
//! Arna Kennerüd, Skycaptain {2}{W}{U}{B}
//! Legendary Creature — Human Knight, 4/4
//!
//! Flying, lifelink
//! Ward—Discard a card.
//! Whenever a modified creature you control attacks, double the number of each kind of counter on
//! it. Then for each nontoken permanent attached to it, create a token that's a copy of that
//! permanent attached to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ArnaKennerudSkycaptain
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[creature(), Filter::Modified, yours()])),
        ))
        .effect(&sequence(&[
            double_each_kind_of_counter(Objects::TriggeredOn),
            create_copies_arriving(
                you(),
                permanents(Filter::All(&[
                    nontoken(),
                    Filter::AttachedTo(&Objects::TriggeredOn),
                ])),
                Amount::Fixed(1),
                None,
                &Arrival::attached_to(&Objects::TriggeredOn),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
