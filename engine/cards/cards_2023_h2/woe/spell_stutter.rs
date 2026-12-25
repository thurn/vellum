// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Stutter {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2} plus an additional {1} for each Faerie you
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{2} plus an additional {1} for each Faerie you control".
static PRICE: Amount = Amount::Plus(
    2,
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Faerie),
        Filter::Whose(&Players::You),
    ]))),
);

pub static CARD: CardDef = Printed::SpellStutter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&PRICE)),
        ))])
    .card();
