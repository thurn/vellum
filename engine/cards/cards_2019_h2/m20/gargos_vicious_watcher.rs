// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargos, Vicious Watcher {3}{G}{G}{G}
//! Legendary Creature — Hydra, 8/7
//!
//! Vigilance
//! Hydra spells you cast cost {4} less to cast.
//! Whenever a creature you control becomes the target of a spell, Gargos fights up to one target
//! creature you don't control.
// End of the generated card header.
// Provisional (unread e603c6740d70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpell,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GargosViciousWatcher
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Hydra),
            SpellCost::Less(4),
        )),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
    ])
    .card();
