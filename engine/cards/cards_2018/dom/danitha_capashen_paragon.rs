// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha Capashen, Paragon {2}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! First strike, vigilance, lifelink
//! Aura and Equipment spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanithaCapashenParagon
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
        SpellCost::Less(1),
    ))])
    .card();
