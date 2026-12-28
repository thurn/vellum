// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver, Brash Blur {R}
//! Legendary Creature — Mutant Hero, 1/1
//!
//! If Quicksilver, Brash Blur is in your opening hand, you may begin the game with him on the
//! battlefield.
//! Haste
//! Power-up — {4}{R}: Put a +1/+1 counter and a double strike counter on Quicksilver. (Activate
//! each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "Begin the game with him on the battlefield."
static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::QuicksilverBrashBlur
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::activated(Cost::mana(mana("{4}{R}")))
            .power_up()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                add_counters(this(), CounterKind::DoubleStrike, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
