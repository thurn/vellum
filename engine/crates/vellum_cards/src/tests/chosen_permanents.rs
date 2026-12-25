//! A creature another chose as it entered, once a different player controls it.
//!
//! The ruling of 2022-09-09: "If Tyrannical Pitlord’s leaves-the-battlefield triggered ability
//! resolves while its controller is not the same as the controller of the chosen creature, that
//! creature will not be sacrificed." See [CR 701.21a]: "A player can’t sacrifice something that isn’t a permanent,
//! or something that’s a permanent they don’t control." `XMage` and Forge both sacrifice it.
//!
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a

use crate::CARDS;
use crate::library::piles_and_chosen_permanents::STOLEN_AND_LEFT_ALONE;

#[test]
fn a_chosen_creature_another_player_controls_is_not_sacrificed() {
    vellum_scenario::run(&CARDS, &STOLEN_AND_LEFT_ALONE).unwrap_or_else(|e| panic!("{e}"));
}
