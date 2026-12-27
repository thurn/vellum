// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessings of Nature {4}{G}
//! Sorcery
//!
//! Distribute four +1/+1 counters among any number of target creatures.
//! Miracle {G} (You may cast this card for its miracle cost when you draw it if it's the first card
//! you drew this turn.)
// End of the generated card header.
// Provisional (unread 7cfc921482c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessingsOfNature
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature().range(0, 4))
            .effect(&distribute_counters(CounterKind::PlusOne, 4)),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{G}"))])
    .card();
