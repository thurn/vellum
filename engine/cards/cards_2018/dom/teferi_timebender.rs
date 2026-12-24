// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Timebender {4}{W}{U}
//! Legendary Planeswalker — Teferi, loyalty 5
//!
//! +2: Untap up to one target artifact or creature.
//! −3: You gain 2 life and draw two cards.
//! −9: Take an extra turn after this one.
// End of the generated card header.
// Provisional (unread 6de7f67bcf77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferiTimebender
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty(-3))
            .effect(&sequence(&[gain_life(you(), 2), draw(you(), 2)])),
        Ability::activated(Cost::loyalty(-9)).effect(&extra_turn(you())),
    ])
    .card();
