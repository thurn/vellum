// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Mother Mouser {4}
//! Artifact Creature — Robot, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! Whenever this creature attacks, double the number of +1/+1 counters on it.
//! When this creature dies, create a number of 1/1 colorless Robot artifact creature tokens equal
//! to the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Big Mother Mouser
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::BigMotherMouser
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        whenever_attacks(&double_counters(this(), CounterKind::PlusOne)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &ROBOT,
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Arrival::NONE,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2)
            .says_number_of()
            .refers(&[(1, Reference::Name)]),
    ])
    .card()
    .creating(&[&ROBOT]);
