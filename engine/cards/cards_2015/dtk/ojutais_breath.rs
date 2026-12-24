// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai's Breath {2}{U}
//! Instant
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 35945e1cf751, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjutaisBreath
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::rebound(),
    ])
    .card();
