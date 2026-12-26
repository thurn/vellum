// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestus Sanctifier {2}{W}
//! Creature — Human Cleric, 3/2
//!
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, look at the top two cards of your library. Put
//! one of them into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_TO_GRAVEYARD: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Graveyard,
    different: None,
};

pub static CARD: CardDef = Printed::CelestusSanctifier
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&dig_looking(
            you(),
            Amount::Fixed(2),
            Taken::Choose(&ONE_TO_GRAVEYARD),
            LibraryRest::Top,
        )),
    ])
    .card();
