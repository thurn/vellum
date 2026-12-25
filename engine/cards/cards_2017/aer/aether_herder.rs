// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Herder {3}{G}
//! Creature — Elf Artificer Druid, 3/3
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo
//! artifact creature token.
// End of the generated card header.
// Provisional (unread 0e49d360beb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aether Herder
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::AetherHerder
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            if_then(if_you_do(), &create_tokens(you(), &SERVO, 1)),
        ])),
    ])
    .card()
    .creating(&[&SERVO]);
