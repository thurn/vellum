// Generated from the card store by `just card header`: notes go below the end marker.
//! Wood Sage {G}{U}
//! Creature — Human Druid, 1/1
//!
//! {T}: Choose a creature card name. Reveal the top four cards of your library and put all of them
//! with that name into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);
const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);
const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::WoodSage
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        choose_name_among(you(), &CREATURE),
        reveal(top_of_library(&Players::You, 4)),
        return_to_hand(matching(&REVEALED, NAMED)),
        put_into_graveyard(matching(&REVEALED, Filter::Not(&NAMED))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
