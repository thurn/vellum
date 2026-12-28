// Generated from the card store by `just card header`: notes go below the end marker.
//! Complicate {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {3}.
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
//! When you cycle this card, you may counter target spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Complicate
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{3}"))),
        Ability::cycling(mana("{2}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::spell())
            .effect(&may(
                you(),
                &unless_its_controller_pays(&counter(target()), mana("{1}")),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
