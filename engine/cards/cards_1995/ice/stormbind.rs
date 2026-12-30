// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormbind {1}{R}{G}
//! Enchantment
//!
//! {2}, Discard a card at random: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stormbind
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORMBIND: &str = Card::Stormbind;

    pub const SCENARIOS: &[Scenario] = &[
        // The discard is a cost, paid as the ability is activated.
        Scenario::new("Stormbind discards a card to deal 2 damage")
            .battlefield(P0, &[STORMBIND, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.activates(STORMBIND, 0),
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, Card::Island, 1),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
