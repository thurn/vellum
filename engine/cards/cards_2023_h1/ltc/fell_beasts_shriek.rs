// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Beast's Shriek {U}{R}
//! Sorcery
//!
//! Each opponent chooses a creature they control. Tap and goad the chosen creatures. (Until your
//! next turn, those creatures attack each combat if able and attack a player other than you if
//! able.)
//! Splice onto instant or sorcery {2}{U}{R} (As you cast an instant or sorcery spell, you may
//! reveal this card from your hand and pay its splice cost. If you do, add this card's effects to
//! that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

pub static CARD: CardDef = Printed::FellBeastsShriek
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &choose(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            Effect::Tap(those()),
            goad(those()),
        ])),
        Ability::splice_onto(&INSTANT_OR_SORCERY, mana("{2}{U}{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
