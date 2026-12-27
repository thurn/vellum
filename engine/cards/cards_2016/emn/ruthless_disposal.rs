// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Disposal {4}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card and sacrifice a creature.
//! Two target creatures each get -13/-13 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessDisposal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, creature()))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-13, -13)],
            Duration::EndOfTurn,
        ))])
    .additional_cost(&[
        CostPart::discard(Filter::Any),
        CostPart::sacrifice(creature()),
    ])
    .card();
