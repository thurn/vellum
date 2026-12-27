// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Slaver {3}{B}{B}
//! Creature — Zombie Horror, 3/5
//!
//! Whenever a creature dealt damage by this creature this turn dies, return it to the battlefield
//! under your control. That creature is a black Zombie in addition to its other colors and types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::DreadSlaver
    .abilities(&[
        Ability::triggered(&DAMAGED_CREATURE_DIES).effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(
                Objects::TriggeredOnIn(Zone::Graveyard),
                you(),
            )),
            modify(
                those(),
                &[
                    Modification::AddColors(Colors::BLACK),
                    Modification::AddSubtype(Subtype::Zombie),
                ],
                Duration::Indefinite,
            ),
        ])),
    ])
    .card();
