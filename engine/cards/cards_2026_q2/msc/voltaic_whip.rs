// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Whip {2}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has "Whenever this creature attacks alone, you draw a card and
//! lose 1 life."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ce61fd057304, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltaicWhip
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        })
        .joined(&[vellum_card::Join::And]),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .card();
