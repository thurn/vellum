// Generated from the card store by `just card header`: notes go below the end marker.
//! Maddening Wind {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to
//! that player.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaddeningWind
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{G}"))),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIND: &str = Card::MaddeningWind;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the enchanted creature's controller takes 2 in their own upkeep")
                .at(2, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .battlefield(P1, &[BEAR])
                .hand(P0, &[WIND])
                .library(P0, &[Card::Island; 8])
                .library(P1, &[Card::Island; 8])
                .actions(&[
                    ME.casts(WIND),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.life(20),
                    THEM.life(18),
                ]),
        ];
}
