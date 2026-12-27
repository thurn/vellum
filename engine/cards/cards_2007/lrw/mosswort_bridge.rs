// Generated from the card store by `just card header`: notes go below the end marker.
//! Mosswort Bridge
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {G}.
//! {G}, {T}: You may play the exiled card without paying its mana cost if creatures you control
//! have total power 10 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOTAL_POWER_TEN: Condition = Condition::Compare(
    Amount::Power(permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::MosswortBridge
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&if_then(
            TOTAL_POWER_TEN,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
