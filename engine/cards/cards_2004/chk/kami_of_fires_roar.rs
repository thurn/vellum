// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Fire's Roar {3}{R}
//! Creature — Spirit, 2/3
//!
//! Whenever you cast a Spirit or Arcane spell, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 6e5c58b1b036, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfFiresRoar
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(target()),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
