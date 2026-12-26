// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcrist, Goblin-cleaver {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has trample.
//! Whenever equipped creature deals combat damage to a player, choose a creature type. Create a
//! Treasure token for each creature you control of that type.
//! Equip {3}
// End of the generated card header.
// Provisional (unread e88ff62de8ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OrcristGoblinCleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]))),
                Arrival::NONE,
            ),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[&TREASURE]);
