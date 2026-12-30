// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenants of the Guard {4}{W}
//! Creature — Human Soldier, 2/2
//!
//! Council's dilemma — When this creature enters, starting with you, each player votes for strength
//! or numbers. Put a +1/+1 counter on this creature for each strength vote and create a 1/1 white
//! Soldier creature token for each numbers vote.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::LieutenantsOfTheGuard
    .abilities(&[when_enters(&Effect::vote(
        &["strength", "numbers"],
        &sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Votes(0),
            },
            create_tokens_arriving(you(), &SOLDIER, Amount::Votes(1), Arrival::NONE),
        ]),
    ))])
    .card()
    .creating(&[&SOLDIER]);
