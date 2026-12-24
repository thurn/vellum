// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Bargain {3}{B}
//! Instant
//!
//! Look at the top three cards of your library. Put two of them into your hand and the other into
//! your graveyard. Dark Bargain deals 2 damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkBargain
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(
            you(),
            3,
            &Choose {
                count: 2,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        ),
        deal_damage_to(you(), 2),
    ]))])
    .card();
