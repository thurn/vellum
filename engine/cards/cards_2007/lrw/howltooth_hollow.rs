// Generated from the card store by `just card header`: notes go below the end marker.
//! Howltooth Hollow
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {B}.
//! {B}, {T}: You may play the exiled card without paying its mana cost if each player has no cards
//! in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CARDS_IN_HAND: Condition = Condition::Compare(
    Amount::Most(Players::EachPlayer, &Amount::Count(&hand_of(&Players::You))),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::HowltoothHollow
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP])).effect(&if_then(
            NO_CARDS_IN_HAND,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
