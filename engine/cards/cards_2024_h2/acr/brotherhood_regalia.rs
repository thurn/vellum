// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Regalia {2}
//! Artifact — Equipment
//!
//! Equipped creature has ward {2}, is an Assassin in addition to its other types, and can't be
//! blocked.
//! Equip legendary creature {1}
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equip legendary creature": a legendary creature you control.
static LEGENDARY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]))];

pub static CARD: CardDef = Printed::BrotherhoodRegalia
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Assassin),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::equip_quality(&LEGENDARY_CREATURE, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
