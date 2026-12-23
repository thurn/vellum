// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary Escort {1}{U}
//! Artifact Creature — Robot Soldier, 0/4
//!
//! This creature gets +X/+0, where X is the greatest mana value among other artifacts you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The greatest mana value among other artifacts you control".
static GREATEST: Amount = Amount::Greatest(
    Stat::ManaValue,
    &Objects::Other(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ]))),
);

pub static CARD: CardDef = Printed::EmissaryEscort
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&GREATEST, &Amount::Fixed(0))],
    })])
    .card();
