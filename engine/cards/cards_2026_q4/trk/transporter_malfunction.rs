// Generated from the card store by `just card header`: notes go below the end marker.
//! Transporter Malfunction {1}{R}
//! Sorcery
//!
//! Transporter Malfunction deals 3 damage to any target.
//! Beam me up {3}{R}{R}{R} (You may cast this card from your graveyard for {3}{R}{R}{R} if you also
//! return a creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransporterMalfunction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .casting(&[CastingOption::beam_me_up(mana("{3}{R}{R}{R}"))])
    .card();
