// Generated from the card store by `just card header`: notes go below the end marker.
//! Confounding Riddle {2}{U}
//! Instant
//!
//! Choose one —
//! • Look at the top four cards of your library. Put one of them into your hand and the rest into
//! your graveyard.
//! • Counter target spell unless its controller pays {4}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_TO_HAND: Choose = Choose::into_hand(1);

const LOOK: Effect = dig_choose(you(), 4, &ONE_TO_HAND, LibraryRest::Graveyard);

pub static CARD: CardDef = Printed::ConfoundingRiddle
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&LOOK, &[]),
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &[TargetSpec::spell()],
        ),
    ]))])
    .card();
