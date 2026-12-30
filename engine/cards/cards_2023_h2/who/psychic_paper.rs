// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Paper {2}
//! Artifact — Equipment
//!
//! As this Equipment becomes attached to a creature, choose a creature card name and a creature
//! type.
//! Equipped creature has ward {1}, it can't be blocked, and its name and creature type are the last
//! chosen name and creature type.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicPaper
    .abilities(&[
        Ability::replacing(&Replacement::choose_value_as_attached(
            &creature(),
            ChosenKind::CardName,
            Some(&creature()),
        )),
        Ability::replacing(&Replacement::choose_value_as_attached(
            &creature(),
            ChosenKind::CreatureType,
            None,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::Chosen {
                    kind: ChosenKind::CardName,
                    set: true,
                },
                Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                },
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
