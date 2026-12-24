// Generated from the card store by `just card header`: notes go below the end marker.
//! Crippling Chill {2}{U}
//! Instant
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 06f39252ebe1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CripplingChill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            draw(you(), 1),
        ]))])
    .card();
