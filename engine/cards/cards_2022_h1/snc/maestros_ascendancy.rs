// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Ascendancy {U}{B}{R}
//! Enchantment
//!
//! Once during each of your turns, you may cast an instant or sorcery spell from your graveyard by
//! sacrificing a creature in addition to paying its other costs. If a spell cast this way would be
//! put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaestrosAscendancy
    .abilities(&[Ability::cast_from_graveyard_each_turn_paying(
        &EachTurnCast {
            spells: instant_or_sorcery(),
            parts: &[CostPart::sacrifice(creature())],
            exiled_instead: true,
        },
    )])
    .card();
