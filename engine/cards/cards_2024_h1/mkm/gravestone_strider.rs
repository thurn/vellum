// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravestone Strider {2}
//! Artifact Creature — Golem, 1/3
//!
//! {1}: Add one mana of any color. Activate only once each turn.
//! {2}, Exile this card from your graveyard: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravestoneStrider
    .abilities(&[
        Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1)).once_each_turn(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .card();
