// Generated from the card store by `just card header`: notes go below the end marker.
//! Biowaste Blob {2}{G}{G}
//! Creature — Ooze, 0/0
//!
//! Oozes you control get +1/+1.
//! At the beginning of your upkeep, if you control a commander, create a token that's a copy of
//! this creature.
// End of the generated card header.
// Provisional (unread 4964fefc56ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiowasteBlob
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Ooze),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Commander, Filter::Whose(&Players::You)]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_copy(you(), this())),
    ])
    .card();
