// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Arbiter Augustin IV {2}{W}{U}
//! Legendary Creature — Human Advisor, 2/3
//!
//! White spells you cast cost {1} less to cast.
//! Blue spells you cast cost {1} less to cast.
//! Spells your opponents cast cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 400b3d53656e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandArbiterAugustinIv
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::WHITE),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::BLUE),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::More(1),
        )),
    ])
    .card();
