// Generated from the card store by `just card header`: notes go below the end marker.
//! Radha, Heart of Keld {1}{R}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! During your turn, Radha has first strike.
//! You may look at the top card of your library any time, and you may play lands from the top of
//! your library.
//! {4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of lands you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::RadhaHeartOfKeld
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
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
        Ability::activated(Cost::mana(mana("{4}{R}{G}")))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(&LANDS, &LANDS)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
