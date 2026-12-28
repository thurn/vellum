// Generated from the card store by `just card header`: notes go below the end marker.
//! Drooling Groodion {3}{B}{B}{G}
//! Creature — Beast, 4/3
//!
//! {2}{B}{G}, Sacrifice a creature: Target creature gets +2/+2 until end of turn. Another target
//! creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DroolingGroodion
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}{G}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
    .effect(&sequence(&[
        modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ),
        modify(
            nth_target(1),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
