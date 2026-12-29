// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Extortionist {3}{W}{W}
//! Creature — Bird Soldier, 4/3
//!
//! Flying
//! Whenever this creature enters or deals combat damage to a player, exile up to one target nonland
//! permanent. For as long as that card remains exiled, its owner may cast it.
//! Whenever another player casts a spell from anywhere other than their hand, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UP_TO_ONE_NONLAND: TargetSpec = TargetSpec::up_to_one(TargetKind::Permanent, nonland());

static EXILE_FOR_ITS_OWNER: Effect = sequence(&[
    exile(target()),
    permit_cast(
        owner_of(those()),
        those(),
        Duration::Indefinite,
        CastTerms::PLAIN,
    ),
]);

pub static CARD: CardDef = Printed::AerialExtortionist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&UP_TO_ONE_NONLAND)
            .effect(&EXILE_FOR_ITS_OWNER),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&UP_TO_ONE_NONLAND)
            .effect(&EXILE_FOR_ITS_OWNER)
            .in_paragraph_before(),
        // Without teams, every other player is an opponent (see CR 102.2).
        Ability::triggered(
            &const { Trigger::casts_outside_hand(Players::EachOpponent, Filter::Any) },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
