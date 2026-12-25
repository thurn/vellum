// Generated from the card store by `just card header`: notes go below the end marker.
//! Lilting Refrain {1}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! Sacrifice this enchantment: Counter target spell unless its controller pays {X}, where X is the
//! number of verse counters on this enchantment.
// End of the generated card header.
// Provisional (unread 9c3ffca85326, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiltingRefrain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::spell())
            .effect(&unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Counters(
                    Objects::This,
                    CounterKind::Verse,
                ))),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();
