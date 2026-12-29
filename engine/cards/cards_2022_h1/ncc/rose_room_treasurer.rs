// Generated from the card store by `just card header`: notes go below the end marker.
//! Rose Room Treasurer {3}{R}
//! Creature — Ogre Warrior, 4/3
//!
//! Alliance — Whenever another creature you control enters, create a Treasure token if this is the
//! first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you
//! do, this creature deals X damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::RoseRoomTreasurer
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(creature_you_control()),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::AtMost,
                Amount::Fixed(2),
            ),
            &create_tokens(you(), &TREASURE, 1),
            &sequence(&[
                may_pay(you(), mana("{X}")),
                reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
            ]),
        )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREASURER: &str = Card::RoseRoomTreasurer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rose Room Treasurer makes two Treasures and then lets you pay nothing")
                .battlefield(
                    P0,
                    &[
                        TREASURER,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
                .actions(&[
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.x(0),
                    Resolve,
                    ME.controls("Treasure Token", 2),
                    THEM.life(20),
                ]),
        ];
}
