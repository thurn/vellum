// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleep of the Dead {U}
//! Sorcery
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Escape—{2}{U}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread 40253c416c21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleepOfTheDead
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{U}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
