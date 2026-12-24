// Generated from the card store by `just card header`: notes go below the end marker.
//! Phylath, World Sculptor {4}{R}{G}
//! Legendary Creature — Elemental, 5/5
//!
//! When Phylath enters, create a 0/1 green Plant creature token for each basic land you control.
//! Landfall — Whenever a land you control enters, put four +1/+1 counters on target Plant you
//! control.
// End of the generated card header.
// Provisional (unread 3f7a2453ac4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Phylath, World Sculptor
static PLANT: CardDef = Token::PlantToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PhylathWorldSculptor
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &PLANT,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::BASIC),
            ]))),
            Arrival::NONE,
        )),
        Ability::triggered(&TRIGGER_1)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Plant),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 4)),
    ])
    .card()
    .creating(&[&PLANT]);
