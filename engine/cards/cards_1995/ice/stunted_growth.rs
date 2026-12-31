// Generated from the card store by `just card header`: notes go below the end marker.
//! Stunted Growth {3}{G}{G}
//! Sorcery
//!
//! Target player chooses three cards from their hand and puts them on top of their library in any
//! order.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StuntedGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&put_back(target_player(), 3))])
    .card();
