// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Returned {1}{B}
//! Enchantment Creature — Zombie, 1/1
//!
//! Bestow {3}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Whenever this creature or enchanted creature attacks, defending player loses 2 life.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE: Face = Printed::SpitefulReturned
    .abilities(&[
        Ability::triggered(
            &Trigger::ATTACKS.also(&Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::AttachedTo,
            )),
        )
        .effect(&lose_life(Players::DefendingPlayer, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .casting(&[CastingOption::bestow(mana("{3}{B}"))]);

pub static CARD: CardDef = card(Card::SpitefulReturned, &[FACE, FACE.bestowed()]);
