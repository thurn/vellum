// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Pike, Fullness of Time {1}{G}{G}
//! Legendary Creature — Human Officer Scout, */*
//!
//! Strange new worlds — Captain Pike's power and toughness are each equal to the number of
//! differently named lands you control.
//! You may look at the top card of your library any time.
//! You may play lands from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount = Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);

pub static CARD: CardDef = Printed::CaptainPikeFullnessOfTime
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&LAND_NAMES, &LAND_NAMES)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
