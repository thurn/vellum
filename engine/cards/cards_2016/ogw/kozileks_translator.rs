// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Translator {4}{B}
//! Creature — Eldrazi Drone, 3/5
//!
//! Devoid (This card has no color.)
//! Pay 1 life: Add {C}. Activate only once each turn. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksTranslator
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::Life(1)]),
        ManaSet::one(ManaColor::Colorless),
    )
    .once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRANSLATOR: &str = Card::KozileksTranslator;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("pays 1 life to add colorless mana at most once each turn")
                .battlefield(P0, &[TRANSLATOR])
                .actions(&[
                    ME.activates(TRANSLATOR, 0),
                    ME.mana(ManaColor::Colorless, 1),
                    ME.life(19),
                    ME.can_activate(TRANSLATOR, false),
                ]),
        ];
}
