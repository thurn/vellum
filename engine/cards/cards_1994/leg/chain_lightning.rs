// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Lightning {R}
//! Sorcery
//!
//! Chain Lightning deals 3 damage to any target. Then that player or that permanent's controller
//! may pay {R}{R}. If the player does, they may copy this spell and may choose a new target for
//! that copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEY: Players = Players::TargetOrController(SpecIx::new(0));

pub static CARD: CardDef = Printed::ChainLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            may_pay(THEY, mana("{R}{R}")),
            if_then(
                if_you_do(),
                &may(THEY, &copy_spell_for(THEY, Objects::This)),
            ),
        ]))])
    .card();
