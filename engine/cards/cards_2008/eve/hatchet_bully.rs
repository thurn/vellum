// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatchet Bully {3}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! {2}{R}, {T}, Put a -1/-1 counter on a creature you control: This creature deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HatchetBully
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::TAP, CostPart::blight(1)],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BULLY: &str = Card::HatchetBully;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hatchet Bully takes its own -1/-1 counter when it is the only creature")
                .battlefield(P0, &[BULLY, Card::Mountain, Card::Mountain, Card::Mountain])
                .actions(&[
                    ME.activates(BULLY, 0),
                    ME.targets_player(THEM),
                    ME.counters(BULLY, CounterKind::MinusOne, 1),
                    ME.tapped(BULLY, 1),
                    Resolve,
                    THEM.life(18),
                ]),
        ];
}
