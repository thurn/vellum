// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockalanche {2}{G}
//! Sorcery — Lesson
//!
//! Earthbend X, where X is the number of Forests you control. (Target land you control becomes a
//! 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is
//! exiled, return it to the battlefield tapped.)
//! Flashback {5}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rockalanche
    .abilities(&[Ability::spell()
        .target(&earthbend_target())
        .effect(&earthbend(
            target(),
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                yours(),
            ]))),
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{G}"),
        parts: &[],
    }])
    .card();
