// Generated from the card store by `just card header`: notes go below the end marker.
//! Eater of Virtue {1}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature dies, exile it.
//! Equipped creature gets +2/+0.
//! As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The same
//! is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink,
//! menace, protection, reach, trample, and vigilance.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_WITH_THIS: LentFrom = LentFrom::ExiledWithThis(Filter::Any);

/// The equipped creature has the same "hexproof from [quality]" as the exiled card.
const BORROWED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::EaterOfVirtue
    .abilities(&[
        Ability::triggered(&EQUIPPED_DIES)
            .effect(&exile_linked(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::BorrowKeywords {
                    keywords: BORROWED,
                    from: &EXILED_WITH_THIS,
                },
                Modification::BorrowProtection(&EXILED_WITH_THIS),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

static EQUIPPED_DIES: Trigger = Trigger::of(TriggerEvent::Dies, vellum_card::Subject::AttachedTo);
