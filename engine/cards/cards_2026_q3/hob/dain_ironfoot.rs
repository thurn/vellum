// Generated from the card store by `just card header`: notes go below the end marker.
//! Dáin Ironfoot {2}{R}
//! Legendary Creature — Dwarf Warrior, 1/4
//!
//! When Dáin enters, create a colorless Equipment artifact token named Axe with "Equipped creature
//! gets +1/+0" and equip {2}. When you do, attach it to target creature you control.
//! Whenever Dáin attacks, each equipped attacking creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Dáin Ironfoot
static AXE: CardDef = Token::Axe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(ManaCost::generic(2)),
    ])
    .card();

pub static CARD: CardDef = Printed::DainIronfoot
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &AXE, 1),
            reflexive_carrying_objects(Condition::Did, 2, &Objects::Those),
        ])),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                creature(),
                Filter::Attacking,
                Filter::Equipped,
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(Objects::Carried, target())),
    ])
    .card()
    .creating(&[&AXE]);
