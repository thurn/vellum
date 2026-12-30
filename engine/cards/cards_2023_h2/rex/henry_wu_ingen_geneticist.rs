// Generated from the card store by `just card header`: notes go below the end marker.
//! Henry Wu, InGen Geneticist {B}{G}{U}
//! Legendary Creature — Human Scientist, 1/4
//!
//! Henry Wu and other Human creatures you control have exploit. (When a creature with exploit
//! enters, you may sacrifice a creature.)
//! Whenever a creature you control exploits a non-Human creature, draw a card. If the exploited
//! creature had power 3 or greater, create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Whenever a creature you control exploits a non-Human creature".
const EXPLOITS_A_NON_HUMAN: Trigger = Trigger::of(
    TriggerEvent::ExploitsMatching(&Filter::All(&[
        creature(),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
    ])),
    vellum_card::Subject::A(creature_you_control()),
);

/// "If the exploited creature had power 3 or greater".
const HAD_POWER_THREE: Condition = Condition::Compare(
    Amount::Power(Objects::TriggeredOn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::HenryWuIngenGeneticist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::AnyOf(&[
                Filter::OneOf(&Objects::This),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&EXPLOITS_A_NON_HUMAN).effect(&sequence(&[
            draw(you(), 1),
            if_then(HAD_POWER_THREE, &create_tokens(you(), &TREASURE, 1)),
        ])),
    ])
    .grants(&[Ability::exploit()])
    .card()
    .creating(&[&TREASURE]);
