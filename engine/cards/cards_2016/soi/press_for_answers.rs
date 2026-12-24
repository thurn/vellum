// Generated from the card store by `just card header`: notes go below the end marker.
//! Press for Answers {1}{U}
//! Sorcery
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread e4847c4fd70e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::PressForAnswers
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
