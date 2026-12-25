// Generated from the card store by `just card header`: notes go below the end marker.
//! Push {1}{W/B}
//! Sorcery
//!
//! Destroy target tapped creature.
//!
//! Pull {4}{B/R}{B/R}
//! Sorcery
//!
//! Put up to two target creature cards from a single graveyard onto the battlefield under your
//! control. They gain haste until end of turn. Sacrifice them at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PushPull,
    PrintedShape::Push,
    &[
        Printed::Push.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Tapped,
            ])))
            .effect(&destroy(target()))]),
        Printed::Pull.abilities(&[
            Ability::spell()
                .target(
                    &TargetSpec::up_to(
                        2,
                        TargetKind::GraveyardCard,
                        Filter::Types(Types::CREATURE),
                    )
                    .same_owner(),
                )
                .effect(&sequence(&[
                    put_onto_battlefield(&PutOnto {
                        objects: target(),
                        under: Some(Players::You),
                        tapped: false,
                        linked: false,
                        attacking: None,
                        attacking_if: None,
                        counters_if: None,
                        counters: &[],
                        changed: &[],
                    }),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                    delay_with(1, those()),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&sacrifice(carried_objects_you_control())),
        ]),
    ],
);
