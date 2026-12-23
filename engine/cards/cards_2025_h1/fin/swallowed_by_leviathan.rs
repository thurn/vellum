// Generated from the card store by `just card header`: notes go below the end marker.
//! Swallowed by Leviathan {2}{U}
//! Instant
//!
//! Choose target spell. Surveil 2, then counter the chosen spell unless its controller pays {1} for
//! each card in your graveyard. (To surveil 2, look at the top two cards of your library, then put
//! any number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwallowedByLeviathan
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            surveil(you(), 2),
            unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Count(&graveyard_of(
                    &Players::You,
                )))),
            ),
        ]))])
    .card();
