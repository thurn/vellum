// Generated from the card store by `just card header`: notes go below the end marker.
//! Reduce {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {3}.
//!
//! Rubble {2}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Up to three target lands don't untap during their controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ReduceRubble,
    PrintedShape::Reduce,
    &[
        Printed::Reduce.abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))]),
        Printed::Rubble
            .abilities(&[Ability::spell()
                .target(&TargetSpec::up_to(
                    3,
                    TargetKind::Permanent,
                    Filter::Types(Types::LAND),
                ))
                .effect(&skip_next_untap(target()))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
