// Generated from the card store by `just card header`: notes go below the end marker.
//! Hangarback Walker {X}{X}
//! Artifact Creature — Construct, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying for
//! each +1/+1 counter on this creature.
//! {1}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 148c136a447c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hangarback Walker
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HangarbackWalker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &THOPTER,
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&THOPTER]);
