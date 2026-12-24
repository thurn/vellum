// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Heretic {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! {T}: Exile target creature card from a graveyard.
// End of the generated card header.
// Provisional (unread d14ffc8cce9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrabenHeretic
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&exile(target()))])
    .card();
