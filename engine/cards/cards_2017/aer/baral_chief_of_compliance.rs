// Generated from the card store by `just card header`: notes go below the end marker.
//! Baral, Chief of Compliance {1}{U}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever a spell or ability you control counters a spell, you may draw a card. If you do,
//! discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaralChiefOfCompliance
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::counters_a_spell(Players::You)).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(if_you_do(), &discard(you(), 1)),
        ])),
    ])
    .card();
