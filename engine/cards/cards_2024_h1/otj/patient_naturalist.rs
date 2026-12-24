// Generated from the card store by `just card header`: notes go below the end marker.
//! Patient Naturalist {2}{G}
//! Creature — Human Scout, 2/3
//!
//! When this creature enters, mill three cards. Put a land card from among the milled cards into
//! your hand. If you can't, create a Treasure token. (To mill three cards, put the top three cards
//! of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static MILL_THEN_TAKE_LAND: Effect = sequence(&[
    mill(you(), 3),
    choose(
        you(),
        Objects::Matching(&those(), land()),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &create_tokens(you(), &TREASURE, 1),
    ),
]);

pub static CARD: CardDef = Printed::PatientNaturalist
    .abilities(&[when_enters(&MILL_THEN_TAKE_LAND)])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
