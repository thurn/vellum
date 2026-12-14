// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Dreams {B}{B}{B}
//! Enchantment
//!
//! Whenever an opponent draws a card, this enchantment deals 1 damage to that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderworldDreams
    .abilities(&[Ability::triggered(&Trigger::draws(each_opponent()))
        .effect(&deal_damage_to(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Underworld Dreams damages an opponent on their draw step, not its controller",
        )
        .battlefield(P0, &[Card::UnderworldDreams])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(19),
            ME.life(20),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.life(19),
            ME.life(20),
        ]),
        Scenario::new("Underworld Dreams triggers once for each card an opponent draws")
            .hand(P0, &[Prop::UntargetedSpell])
            .battlefield(
                P0,
                &[
                    Card::UnderworldDreams,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island; 8])
            .library(P1, &[Card::Island; 8])
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                Resolve,
                stack(7),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                THEM.life(13),
                ME.life(20),
            ]),
        Scenario::new(
            "Underworld Dreams does not trigger when a card is put into hand without drawing",
        )
        .hand(P0, &[Prop::Removal])
        .battlefield(
            P0,
            &[
                Card::UnderworldDreams,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(Prop::Removal),
            Resolve,
            THEM.has(Zone::Hand, Prop::Vanilla, 1),
            THEM.life(20),
        ]),
    ];
}
