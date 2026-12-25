// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaming Throne {4}
//! Artifact Creature — Golem, 4/4
//!
//! Ward {2}
//! As this creature enters, choose a creature type.
//! This creature is the chosen type in addition to its other types.
//! If a triggered ability of another creature you control of the chosen type triggers, it triggers
//! an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoamingThrone
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Chosen(ChosenKind::CreatureType),
                ])),
                cause: TriggerCause::Any,
                spells: false,
                another: true,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
