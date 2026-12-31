// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage il-Vec {2}{R}
//! Creature — Human Wizard, 2/2
//!
//! {T}, Discard a card at random: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageIlVec
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard_at_random(1),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mage il-Vec taps and discards a card to deal 1 damage")
                .battlefield(P0, &[Card::MageIlVec])
                .hand(P0, &[Card::Plains])
                .actions(&[
                    ME.activates(Card::MageIlVec, 0),
                    ME.targets_player(THEM),
                    ME.has(Zone::Graveyard, Card::Plains, 1),
                    Resolve,
                    THEM.life(19),
                ]),
        ];
}
