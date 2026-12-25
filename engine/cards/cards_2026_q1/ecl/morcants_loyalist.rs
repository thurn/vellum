// Generated from the card store by `just card header`: notes go below the end marker.
//! Morcant's Loyalist {1}{B}{G}
//! Creature — Elf Warrior, 3/2
//!
//! Other Elves you control get +1/+1.
//! When this creature dies, return another target Elf card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 01dc57fcea9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorcantsLoyalist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
    ])
    .card();
