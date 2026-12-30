// Generated from the card store by `just card header`: notes go below the end marker.
//! Exterminate! {2}{B}
//! Sorcery
//!
//! Replicate—Tap an untapped Dalek you control. (When you cast this spell, copy it for each time
//! you paid its replicate cost. You may choose new targets for the copies.)
//! Destroy target creature. Its controller loses 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exterminate
    .casting(&[CastingOption::replicate_paying(&[CostPart::tap_n(
        Filter::Subtype(Subtype::Dalek),
        1,
    )])])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                lose_life(controller_of(target()), 3),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
