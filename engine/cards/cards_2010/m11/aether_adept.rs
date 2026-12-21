// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Adept {1}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, return target creature to its owner's hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherAdept
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADEPT: &str = Card::AetherAdept;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Aether Adept must return itself when it enters alone")
                .hand(P0, &[ADEPT])
                .battlefield(P0, &[Card::Island; 3])
                .actions(&[
                    ME.casts(ADEPT),
                    Resolve,
                    ME.controls(ADEPT, 1),
                    stack(1),
                    Resolve,
                    ME.controls(ADEPT, 0),
                    ME.has(Zone::Hand, ADEPT, 1),
                ]),
        ];
}
