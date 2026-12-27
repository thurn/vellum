// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Emissary {3}{U}
//! Enchantment Creature — Crab, 3/3
//!
//! Bestow {5}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Whenever this creature or enchanted creature deals combat damage to a player, draw a card.
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const FACE: Face = Printed::ThassasEmissary
    .abilities(&[
        // The damage matcher finds no host of "this creature or enchanted creature", so each
        // is an ability of the one paragraph. A bestowed Aura deals no combat damage, so the
        // two never both trigger.
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1))
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .casting(&[CastingOption::bestow(mana("{5}{U}"))]);

pub static CARD: CardDef = card(Card::ThassasEmissary, &[FACE, FACE.bestowed()]);
