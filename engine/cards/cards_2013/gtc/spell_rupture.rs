// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Rupture {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}, where X is the greatest power among
//! creatures you control.
// End of the generated card header.
// Provisional (unread 5706585ac9d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellRupture
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
