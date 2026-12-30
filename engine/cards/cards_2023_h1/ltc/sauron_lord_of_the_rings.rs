// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron, Lord of the Rings {5}{U}{B}{R}
//! Legendary Creature — Avatar Horror, 9/9
//!
//! When you cast this spell, amass Orcs 5, mill five cards, then return a creature card from your
//! graveyard to the battlefield.
//! Trample
//! Whenever a commander an opponent controls dies, the Ring tempts you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::EachOpponent),
        Filter::Commander,
    ])),
);

pub static CARD: CardDef = Printed::SauronLordOfTheRings
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&sequence(&[
                amass(crate::tokens::ORCS, 5),
                mill(you(), 5),
                sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
            ])),
        Ability::triggered(&TRIGGER_0).effect(&ring_tempts(you())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then])])
    .card()
    .creating(&[
        &crate::tokens::ORC_ARMY,
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
