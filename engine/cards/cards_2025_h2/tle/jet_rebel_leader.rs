// Generated from the card store by `just card header`: notes go below the end marker.
//! Jet, Rebel Leader {3}{W}
//! Legendary Creature — Human Rebel Ally, 3/4
//!
//! Whenever Jet attacks, look at the top five cards of your library. You may put a creature card
//! with mana value 3 or less from among them onto the battlefield tapped and attacking. Put the
//! rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JetRebelLeader
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::All(&[creature(), mana_value_at_most(3)]),
            to: PutTo::BattlefieldAttacking,
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
