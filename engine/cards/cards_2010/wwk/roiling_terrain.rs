// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Terrain {2}{R}{R}
//! Sorcery
//!
//! Destroy target land, then Roiling Terrain deals damage to that land's controller equal to the
//! number of land cards in that player's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilingTerrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(land()))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Players(its_controller()),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &its_controller(),
                    Filter::Types(Types::LAND),
                )),
            },
        ]))])
    .card();
