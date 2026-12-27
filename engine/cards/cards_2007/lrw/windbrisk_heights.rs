// Generated from the card store by `just card header`: notes go below the end marker.
//! Windbrisk Heights
//! Land
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! This land enters tapped.
//! {T}: Add {W}.
//! {W}, {T}: You may play the exiled card without paying its mana cost if you attacked with three
//! or more creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKED_WITH_THREE: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CreaturesAttacked, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::WindbriskHeights
    .abilities(&[
        Ability::hideaway(4),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&if_then(
            ATTACKED_WITH_THREE,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
