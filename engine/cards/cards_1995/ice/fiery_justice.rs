// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Justice {R}{G}{W}
//! Sorcery
//!
//! Fiery Justice deals 5 damage divided as you choose among any number of targets. Target opponent
//! gains 5 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryJustice
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::any_target().range(0, 5), TargetSpec::opponent()])
        .effect(&sequence(&[deal_divided(5), gain_life(nth_target_player(1), 5)]))])
    .card();
