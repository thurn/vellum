// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Destiny {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying, haste, and "{1}: This creature gets +1/+0 until
//! end of turn." It's a Dragon in addition to its other types.
//! When enchanted creature dies, return this card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconicDestiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Dragon),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_hand(this_card_in_graveyard())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(2, Reference::It), (3, Reference::It)]),
        Wording::of(2).refers(&[(2, Reference::It)]),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
