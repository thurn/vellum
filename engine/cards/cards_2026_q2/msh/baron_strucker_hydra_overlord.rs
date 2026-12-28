// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron Strucker, HYDRA Overlord {2}{B}
//! Legendary Creature — Human Villain, 2/2
//!
//! Villain spells you cast cost {1} less to cast.
//! Whenever another Villain you control enters, you may have it connive. Do this only once each
//! turn. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on
//! that creature.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaronStruckerHydraOverlord
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Villain),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::Another(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&may(
            you(),
            &Effect::Keyword(&KeywordEffect::Connive {
                objects: Objects::TriggeredOn,
                count: Amount::Fixed(1),
            }),
        ))
        .do_only_once_each_turn(),
    ])
    .card();
