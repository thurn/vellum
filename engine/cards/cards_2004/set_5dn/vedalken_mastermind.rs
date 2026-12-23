// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Mastermind {U}{U}
//! Creature — Vedalken Wizard, 1/2
//!
//! {U}, {T}: Return target permanent you control to its owner's hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenMastermind
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTERMIND: &str = Card::VedalkenMastermind;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vedalken Mastermind returns its target and stays on the battlefield")
                .battlefield(P0, &[MASTERMIND, CREATURE, Card::Island])
                .actions(&[
                    ME.activates(MASTERMIND, 0),
                    ME.targets(CREATURE),
                    Resolve,
                    ME.has(Zone::Hand, CREATURE, 1),
                    ME.controls(MASTERMIND, 1),
                ]),
        ];
}
