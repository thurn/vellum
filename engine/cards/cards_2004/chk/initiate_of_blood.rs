// Generated from the card store by `just card header`: notes go below the end marker.
//! Initiate of Blood {3}{R}
//! Creature — Ogre Shaman, 2/2
//!
//! {T}: This creature deals 1 damage to target creature that was dealt damage this turn. When that
//! creature dies this turn, flip this creature.
//!
//! Goka the Unjust
//! Legendary Creature — Ogre Shaman, 4/4
//!
//! {T}: Goka deals 4 damage to target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
);

pub static CARD: CardDef = card_with_shape(
    Card::InitiateOfBlood,
    PrintedShape::InitiateOfBlood,
    &[
        Printed::InitiateOfBlood.abilities(&[
            Ability::activated(Cost::TAP)
                .target(&DAMAGED)
                .effect(&sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(1),
                    },
                    delay_with(1, target()),
                ])),
            Ability::triggered(
                &Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
                )
                .until(Duration::EndOfTurn),
            )
            .effect(&flip(this())),
        ]),
        Printed::GokaTheUnjust.abilities(&[Ability::activated(Cost::TAP).target(&DAMAGED).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
        )]),
    ],
);
