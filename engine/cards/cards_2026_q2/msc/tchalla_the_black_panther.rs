// Generated from the card store by `just card header`: notes go below the end marker.
//! T'Challa, the Black Panther {1}{G}{W}
//! Legendary Creature — Human Noble Hero, 2/2
//!
//! Whenever T'Challa enters or attacks, create a tapped Vibranium token. (It's an artifact with
//! indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
//! Whenever you cast an artifact spell with mana value 4 or greater, put two +1/+1 counters on
//! T'Challa.
// End of the generated card header.
// Provisional (unread 8a582dccac54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::VIBRANIUM;
static PAIRED_EFFECT_0: Effect = create_tapped_tokens(you(), &VIBRANIUM, 1);
const TRIGGER_1: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_least(4)]) },
);

pub static CARD: CardDef = Printed::TchallaTheBlackPanther
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card()
    .creating(&[&VIBRANIUM]);
