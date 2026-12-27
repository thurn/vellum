// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyward Eye Prophets {3}{G}{W}{U}
//! Creature — Human Wizard, 3/3
//!
//! Vigilance
//! {T}: Reveal the top card of your library. If it's a land card, put it onto the battlefield.
//! Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywardEyeProphets
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        reveal(top_of_library(&you(), 1)),
        if_else(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &put_onto_battlefield(&onto_battlefield(those())),
            &return_to_hand(those()),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
