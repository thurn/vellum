// Generated from the card store by `just card header`: notes go below the end marker.
//! Twigwalker {2}{G}
//! Creature — Insect, 2/2
//!
//! {1}{G}, Sacrifice this creature: Two target creatures each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 6e7b7001e2b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Twigwalker
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
