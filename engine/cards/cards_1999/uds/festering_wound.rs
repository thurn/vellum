// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Wound {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may put an infection counter on this Aura.
//! At the beginning of the upkeep of enchanted creature's controller, this Aura deals X damage to
//! that player, where X is the number of infection counters on this Aura.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringWound
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &add_counters(this(), CounterKind::Infection, 1),
        )),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(that_player()),
            amount: Amount::Counters(Objects::This, CounterKind::Infection),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOUND: &str = Card::FesteringWound;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Festering Wound grows in its controller's upkeep and damages the creature's controller",
    )
    .at(2, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Swamp, Card::Swamp])
    .hand(P0, &[WOUND])
    .battlefield(P1, &[Card::WallOfStone])
    .actions(&[
        ME.casts(WOUND),
        Resolve,
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        THEM.life(20),
        advance_to(4, TurnStep::Upkeep),
        Resolve,
        ME.yes(),
        ME.counters(WOUND, CounterKind::Infection, 1),
        ME.life(20),
        advance_to(5, TurnStep::Upkeep),
        Resolve,
        THEM.life(19),
        ME.life(20),
    ])];
}
