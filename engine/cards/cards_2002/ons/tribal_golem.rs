// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribal Golem {6}
//! Artifact Creature — Golem, 4/4
//!
//! This creature has trample as long as you control a Beast, haste as long as you control a Goblin,
//! first strike as long as you control a Soldier, flying as long as you control a Wizard, and "{B}:
//! Regenerate this creature" as long as you control a Zombie.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn you_control(subtype: &'static Objects) -> Condition {
    Condition::Compare(
        Amount::Count(subtype),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

static BEAST: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Beast),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

static GOBLIN: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Goblin),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

static SOLDIER: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Soldier),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

static WIZARD: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Wizard),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

static ZOMBIE: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

pub static CARD: CardDef = Printed::TribalGolem
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(you_control(&BEAST)),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(you_control(&GOBLIN)),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(you_control(&SOLDIER)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(you_control(&WIZARD)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(you_control(&ZOMBIE)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
