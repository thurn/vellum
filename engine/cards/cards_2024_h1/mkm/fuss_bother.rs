// Generated from the card store by `just card header`: notes go below the end marker.
//! Fuss {2}{R/W}
//! Instant
//!
//! Put a +1/+1 counter on each attacking creature you control.
//!
//! Bother {4}{W/U}{W/U}
//! Sorcery
//!
//! Create three 1/1 colorless Thopter artifact creature tokens with flying. Surveil 2.
// End of the generated card header.
// Provisional (unread 5aba08a97ce0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fuss // Bother
static THOPTER: CardDef = Token::ThopterTokenC11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::FussBother,
    PrintedShape::Fuss,
    &[
        Printed::Fuss.abilities(&[Ability::spell().effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            CounterKind::PlusOne,
            1,
        ))]),
        Printed::Bother.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &THOPTER, 3),
            surveil(you(), 2),
        ]))]),
    ],
)
.creating(&[&THOPTER]);
