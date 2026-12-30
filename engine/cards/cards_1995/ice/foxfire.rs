// Generated from the card store by `just card header`: notes go below the end marker.
//! Foxfire {2}{G}
//! Instant
//!
//! Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by
//! that creature this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foxfire
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                Effect::Untap(target()),
                prevent_all_combat_damage(target(), PreventSide::ToAndBy),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
