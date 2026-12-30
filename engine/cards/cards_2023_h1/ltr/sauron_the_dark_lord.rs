// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron, the Dark Lord {3}{U}{B}{R}
//! Legendary Creature — Avatar Horror, 7/6
//!
//! Ward—Sacrifice a legendary artifact or legendary creature.
//! Whenever an opponent casts a spell, amass Orcs 1.
//! Whenever an Army you control deals combat damage to a player, the Ring tempts you.
//! Whenever the Ring tempts you, you may discard your hand. If you do, draw four cards.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SauronTheDarkLord
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Supertypes(Supertypes::LEGENDARY),
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        ]))])),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&amass(crate::tokens::ORCS, 1)),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Army),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&ring_tempts(you())),
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) }).effect(&sequence(&[
            may(
                you(),
                &sequence(&[
                    Effect::Discard {
                        player: Players::You,
                        count: Amount::Count(&const { hand_of(&Players::You) }),
                    },
                    if_then(Condition::Did, &draw(you(), 4)),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[
        &crate::tokens::ORC_ARMY,
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
