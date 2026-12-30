// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Triumph {4}{B}
//! Instant
//!
//! If you control a Swamp, you may sacrifice a creature rather than pay this spell's mana cost.
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkTriumph
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Swamp),
        ]))),
        ManaCost::NONE,
        &[CostPart::sacrifice(creature())],
    )])
    .card();
