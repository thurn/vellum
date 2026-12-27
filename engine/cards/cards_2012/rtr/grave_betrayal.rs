// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Betrayal {5}{B}{B}
//! Enchantment
//!
//! Whenever a creature you don't control dies, return it to the battlefield under your control with
//! an additional +1/+1 counter on it at the beginning of the next end step. That creature is a
//! black Zombie in addition to its other colors and types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveBetrayal
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
        ))
        .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[
                    Modification::AddColors(Colors::BLACK),
                    Modification::AddSubtype(Subtype::Zombie),
                ],
                ..onto_battlefield_under(carried_object(), you())
            }),
        ),
    ])
    .card();
