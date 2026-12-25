// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Lavamancer {R}
//! Creature — Human Wizard, 1/1
//!
//! {R}, {T}, Exile two cards from your graveyard: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 85372ba86315, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimLavamancer
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[
            CostPart::TAP,
            CostPart::exile(2, Zone::Graveyard, Filter::Any),
        ],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
