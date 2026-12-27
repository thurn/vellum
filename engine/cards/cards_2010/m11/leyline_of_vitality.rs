// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Vitality {2}{G}{G}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Creatures you control get +0/+1.
//! Whenever a creature you control enters, you may gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static BEGIN_ON_BATTLEFIELD: PutOnto = onto_battlefield(Objects::This);

pub static CARD: CardDef = Printed::LeylineOfVitality
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(creature_you_control()),
                )
            },
        )
        .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
