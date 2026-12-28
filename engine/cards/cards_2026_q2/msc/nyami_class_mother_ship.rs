// Generated from the card store by `just card header`: notes go below the end marker.
//! N'Yami-Class Mother Ship {6}
//! Artifact — Vehicle, 5/7
//!
//! Flying, vigilance, haste
//! Whenever this Vehicle deals combat damage to a player, look at the top card of your library. If
//! it's a permanent card, you may put it onto the battlefield. If you don't put it onto the
//! battlefield, put it into your hand.
//! Crew 3
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAY_PUT_PERMANENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::PERMANENT),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::NyamiClassMotherShip
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&dig_choose(
            you(),
            1,
            &MAY_PUT_PERMANENT,
            LibraryRest::Hand,
        )),
        Ability::crew(3),
    ])
    .card();
