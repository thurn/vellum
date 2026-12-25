// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Torment {1}{B}{B}
//! Enchantment Creature — Demon, 3/3
//!
//! Bestow {3}{B}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Flying
//! At the beginning of your upkeep, you lose 1 life.
//! Enchanted creature gets +3/+3 and has flying.
// End of the generated card header.
// Provisional (unread 3b8116c1de43, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::HeraldOfTorment
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .says_you()
            .effect(&lose_life(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .casting(&[CastingOption::Bestow(mana("{3}{B}{B}"))]);

pub static CARD: CardDef = card(Card::HeraldOfTorment, &[FACE, FACE.bestowed()]);
