// Generated from the card store by `just card header`: notes go below the end marker.
//! Death-Mask Duplicant {7}
//! Artifact Creature — Shapeshifter, 5/5
//!
//! Imprint — {1}: Exile target creature card from your graveyard.
//! As long as a card exiled with this creature has flying, this creature has flying. The same is
//! true for fear, first strike, double strike, haste, landwalk, protection, and trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_WITH_THIS: LentFrom = LentFrom::ExiledWithThis(Filter::Any);

const BORROWED: Keywords = Keywords::FLYING
    .union(Keywords::FEAR)
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::HASTE)
    .union(Keywords::ANY_LANDWALK)
    .union(Keywords::TRAMPLE);

pub static CARD: CardDef = Printed::DeathMaskDuplicant
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::BorrowKeywords {
                    keywords: BORROWED,
                    from: &EXILED_WITH_THIS,
                },
                Modification::BorrowProtection(&EXILED_WITH_THIS),
            ],
        }),
    ])
    .card();
