// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancy {2}{R}{R}
//! Enchantment
//!
//! {3}, Discard a card at random: This enchantment deals damage to any target equal to the mana
//! value of the discarded card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Pyromancy
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::discard_at_random(1)]))
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::Paid(CostAction::Discard)),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PYROMANCY: &str = Card::Pyromancy;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pyromancy deals damage equal to the discarded card's mana value")
                .battlefield(
                    P0,
                    &[PYROMANCY, Card::Mountain, Card::Mountain, Card::Mountain],
                )
                .hand(P0, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(PYROMANCY, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
