// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinerock Knoll
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {R}.
//! {R}, {T}: You may play the exiled card without paying its mana cost if an opponent was dealt 7
//! or more damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_DEALT_SEVEN: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Tally(Players::You, Tally::DamageTaken, Span::ThisTurn),
    ),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::SpinerockKnoll
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&if_then(
            OPPONENT_DEALT_SEVEN,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
