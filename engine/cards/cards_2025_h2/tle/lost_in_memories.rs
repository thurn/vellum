// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in Memories {1}{R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! Enchanted creature gets +1/+1 and has "Whenever this creature deals combat damage to a player,
//! target instant or sorcery card in your graveyard gains flashback until end of turn. The
//! flashback cost is equal to its mana cost." (You may cast that card from your graveyard for its
//! flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (unread ef8f8153a93d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInMemories
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        })
        .recipient_first(),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&gain_flashback(target())),
    ])
    .card();
