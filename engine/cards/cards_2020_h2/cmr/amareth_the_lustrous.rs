// Generated from the card store by `just card header`: notes go below the end marker.
//! Amareth, the Lustrous {3}{G}{W}{U}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever another permanent you control enters, look at the top card of your library. If it
//! shares a card type with that permanent, you may reveal that card and put it into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "Whenever another permanent you control enters".
const ANOTHER_ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::Another(yours()));

pub static CARD: CardDef = Printed::AmarethTheLustrous
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&ANOTHER_ENTERS).effect(&dig_choose(
        you(),
        1,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::SharesCardTypeWith(&Objects::TriggeredOn),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Top,
    ))])
    .card();
