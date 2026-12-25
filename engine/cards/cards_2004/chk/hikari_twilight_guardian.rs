// Generated from the card store by `just card header`: notes go below the end marker.
//! Hikari, Twilight Guardian {3}{W}{W}
//! Legendary Creature — Spirit, 4/4
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may exile Hikari. If you do, return it to the
//! battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 953471e26b3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HikariTwilightGuardian
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&sequence(&[
            may(you(), &exile(this())),
            if_then(Condition::Did, &delay_with(1, those())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
