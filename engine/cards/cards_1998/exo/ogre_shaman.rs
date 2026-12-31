// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Shaman {3}{R}{R}
//! Creature — Ogre Shaman, 3/3
//!
//! {2}, Discard a card at random: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreShaman
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ogre Shaman discards a card to deal 2 damage")
                .battlefield(P0, &[Card::OgreShaman, Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::Plains])
                .actions(&[
                    ME.activates(Card::OgreShaman, 0),
                    ME.targets_player(THEM),
                    ME.has(Zone::Graveyard, Card::Plains, 1),
                    Resolve,
                    THEM.life(18),
                ]),
        ];
}
