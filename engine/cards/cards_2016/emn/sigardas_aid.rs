// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda's Aid {W}
//! Enchantment
//!
//! You may cast Aura and Equipment spells as though they had flash.
//! Whenever an Equipment you control enters, you may attach it to target creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SigardasAid
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ])),
            when: When::AsInstant,
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&may(you(), &attach(that_card(), target()))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
