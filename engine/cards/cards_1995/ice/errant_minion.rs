// Generated from the card store by `just card header`: notes go below the end marker.
//! Errant Minion {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, that player may pay any
//! amount of mana. This Aura deals 2 damage to that player. Prevent X of that damage, where X is
//! the amount of mana that player paid this way.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErrantMinion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may_pay(that_player(), mana("{X}")),
            prevent_damage(
                Recipients::Players(that_player()),
                Prevention::OfThisDamage(&Amount::X),
                None,
                PreventSide::To,
                false,
            ),
            deal_damage_to(that_player(), 2),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINION: &str = Card::ErrantMinion;
    const HOST: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller pays 2 for the first upkeep and nothing for the second.
        Scenario::new("Errant Minion's damage is prevented by what its controller pays")
            .hand(P0, &[MINION])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[HOST, Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(MINION),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.x(2),
                THEM.life(20),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                THEM.life(18),
            ]),
    ];
}
