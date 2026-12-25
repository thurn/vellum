// Generated from the card store by `just card header`: notes go below the end marker.
//! Sting, the Glinting Dagger {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has haste.
//! At the beginning of each combat, untap equipped creature.
//! Equipped creature has first strike as long as it's blocking or blocked by a Goblin or Orc.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN_OR_ORC_IN_COMBAT: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Subtype(Subtype::Orc),
    ]),
    Filter::InCombatWith(CombatSide::Either, &Objects::AttachedTo),
]));

const BLOCKING_OR_BLOCKED_BY_GOBLIN_OR_ORC: Condition = Condition::Compare(
    Amount::Count(&GOBLIN_OR_ORC_IN_COMBAT),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::StingTheGlintingDagger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(BLOCKING_OR_BLOCKED_BY_GOBLIN_OR_ORC),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
