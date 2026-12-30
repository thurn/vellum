// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Cannons {2}{R}
//! Enchantment
//!
//! Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X
//! is the number of colors that spell is.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ManaCannons
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ColorsOf(Objects::TriggeredOn),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Deals damage equal to the colors of a two-color spell")
            .battlefield(P0, &[Card::ManaCannons, Card::Forest, Card::Plains])
            .hand(P0, &[Card::Watchwolf])
            .actions(&[
                ME.casts(Card::Watchwolf),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
        Scenario::new("Deals five damage for a spell of all colors")
            .interaction(&[Card::TransguildCourier])
            .battlefield(
                P0,
                &[
                    Card::ManaCannons,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::TransguildCourier])
            .actions(&[
                ME.casts(Card::TransguildCourier),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(15),
            ]),
    ];
}
