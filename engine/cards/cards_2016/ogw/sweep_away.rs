// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweep Away {2}{U}
//! Instant
//!
//! Return target creature to its owner's hand. If that creature is attacking, you may put it on top
//! of its owner's library instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PUT_ON_TOP: Effect = put_into_library(target(), LibraryPosition::Top);
static RETURN: Effect = return_to_hand(target());

pub static CARD: CardDef = Printed::SweepAway
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            if_then(
                Condition::Is(target(), Filter::Attacking),
                &may(Players::You, &PUT_ON_TOP),
            ),
            if_then(Condition::Not(&Condition::Did), &RETURN),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
