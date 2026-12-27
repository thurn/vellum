// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Anafenza {W}
//! Creature — Human Soldier, 1/2
//!
//! Outlast {2}{W} ({2}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Whenever you activate this creature's outlast ability, create a 1/1 white Warrior creature
//! token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::HeraldOfAnafenza
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
        Ability::triggered(&Trigger::ACTIVATES_OWN_OUTLAST).effect(&create_tokens(
            you(),
            &WARRIOR,
            1,
        )),
    ])
    .card()
    .creating(&[&WARRIOR]);
