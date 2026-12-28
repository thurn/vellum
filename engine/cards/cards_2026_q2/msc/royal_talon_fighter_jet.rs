// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Talon Fighter Jet {X}{W}{W}
//! Artifact — Vehicle, 1/1
//!
//! Flying
//! This Vehicle enters with X +1/+1 counters on it.
//! Whenever this Vehicle enters or attacks, create a number of 1/1 white Soldier creature tokens
//! equal to the number of +1/+1 counters on it.
//! Crew 2
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Royal Talon Fighter Jet
static SOLDIER: CardDef = Token::SoldierToken.card();
static PAIRED_EFFECT_1: Effect = create_tokens_arriving(
    you(),
    &SOLDIER,
    Amount::Counters(Objects::This, CounterKind::PlusOne),
    Arrival::NONE,
);

pub static CARD: CardDef = Printed::RoyalTalonFighterJet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::crew(2),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .says_number_of()
            .refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&SOLDIER]);
