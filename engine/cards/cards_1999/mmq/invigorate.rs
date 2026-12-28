// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorate {2}{G}
//! Instant
//!
//! If you control a Forest, rather than pay this spell's mana cost, you may have an opponent gain 3
//! life.
//! Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Invigorate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Forest),
        ]))),
        ManaCost::NONE,
        &[CostPart::OpponentGainsLife(3)],
    )])
    .card();
