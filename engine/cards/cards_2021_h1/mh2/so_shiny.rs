// Generated from the card store by `just card header`: notes go below the end marker.
//! So Shiny {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, if you control a token, tap enchanted creature, then scry 2.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread aa4883658cf5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoShiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Token,
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                Effect::Tap(Objects::AttachedTo),
                scry(you(), 2),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Then]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
