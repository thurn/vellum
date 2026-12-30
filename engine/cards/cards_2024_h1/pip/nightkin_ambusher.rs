// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightkin Ambusher {2}{U}{B}
//! Creature — Mutant Warrior, 4/4
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, target player gets four rad counters.
//! This creature can't be blocked as long as defending player has a rad counter.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightkinAmbusher
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_player_counters(target_player(), CounterKind::Rad, 4)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
