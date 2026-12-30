// Generated from the card store by `just card header`: notes go below the end marker.
//! Renari, Merchant of Marvels {3}{U}
//! Legendary Creature — Dragon Artificer, 2/4
//!
//! You may cast Dragon spells and artifact spells as though they had flash.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenariMerchantOfMarvels
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Types(Types::ARTIFACT),
            ])),
            when: When::AsInstant,
        }),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
