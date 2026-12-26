// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomik, Distinguished Advokist {W}{W}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Flying
//! Lands on the battlefield and land cards in graveyards can't be the targets of spells or
//! abilities your opponents control.
//! Your opponents can't play land cards from graveyards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_ON_BATTLEFIELD: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Types(Types::LAND),
};
const LANDS_IN_GRAVEYARDS: Objects = Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Types(Types::LAND),
};

pub static CARD: CardDef = Printed::TomikDistinguishedAdvokist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedByOpponents(Objects::And(
                &LANDS_ON_BATTLEFIELD,
                &LANDS_IN_GRAVEYARDS,
            )),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::Never,
        }),
    ])
    .card();
