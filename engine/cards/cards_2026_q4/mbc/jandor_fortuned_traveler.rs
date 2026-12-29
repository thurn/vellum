// Generated from the card store by `just card header`: notes go below the end marker.
//! Jandor, Fortuned Traveler {1}{R}{G}{W}
//! Legendary Creature — Human Citizen, 2/4
//!
//! Each Beast, Camel, Horse, Elephant, and Wolf creature you control is a Mount in addition to its
//! other types and has saddle 2. (Tap any number of other creatures you control with total power 2
//! or more: That Mount becomes saddled until end of turn. Saddle only as a sorcery.)
//! Whenever a saddled creature you control attacks, it gets +2/+2 until end of turn. Draw a card.
//! Create a Food token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static MOUNT_TYPES: &[Filter] = &[
    Filter::Subtype(Subtype::Beast),
    Filter::Subtype(Subtype::Camel),
    Filter::Subtype(Subtype::Horse),
    Filter::Subtype(Subtype::Elephant),
    Filter::Subtype(Subtype::Wolf),
];

const SADDLED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Saddled,
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JandorFortunedTraveler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(MOUNT_TYPES),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Mount),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&SADDLED_ATTACKS).effect(&sequence(&[
            modify(
                Objects::TriggeredOn,
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
            create_tokens(you(), &FOOD, 1),
        ])),
    ])
    .grants(&[Ability::saddle(2)])
    .card()
    .creating(&[&FOOD]);
