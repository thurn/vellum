// Generated from the card store by `just card header`: notes go below the end marker.
//! Grip of the Roil {2}{U}
//! Instant
//!
//! Surge {1}{U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Draw a card.
// End of the generated card header.
// Provisional (unread a35aa2772d49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GripOfTheRoil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            draw(you(), 1),
        ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{1}{U}"))])
    .card();
