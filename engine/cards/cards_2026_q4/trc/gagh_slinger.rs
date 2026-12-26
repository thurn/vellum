// Generated from the card store by `just card header`: notes go below the end marker.
//! Gagh Slinger {2}{R}
//! Creature — Klingon Warrior, 3/2
//!
//! Klingon spells and Warrior spells you cast cost {1} less to cast.
//! Whenever another Klingon or Warrior you control enters, this creature deals 1 damage to each
//! opponent.
// End of the generated card header.
// Provisional (unread 48ce9643c702, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Klingon),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::GaghSlinger
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Klingon),
                Filter::Subtype(Subtype::Warrior),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
