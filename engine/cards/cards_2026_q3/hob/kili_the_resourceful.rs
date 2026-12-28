// Generated from the card store by `just card header`: notes go below the end marker.
//! Kíli the Resourceful {1}{W}
//! Legendary Creature — Dwarf Scout, 1/2
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, you may pay {0} rather than pay the equip cost of the
//! first equip ability you activate each turn.
//! Whenever another Dwarf or Equipment you control enters, draw a card. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Dwarf),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::KiliTheResourceful
    .keywords(Keywords::STORIED)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Equip(EquipRule::FirstEachTurnIsFree),
            when: When::AsUsual,
        })
        .only_if(&Condition::Holds(
            you(),
            vellum_card::PlayerDesignation::EnduringStory,
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();
