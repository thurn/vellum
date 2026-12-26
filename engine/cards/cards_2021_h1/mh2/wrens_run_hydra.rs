// Generated from the card store by `just card header`: notes go below the end marker.
//! Wren's Run Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! Reach
//! This creature enters with X +1/+1 counters on it.
//! Reinforce X—{X}{G}{G} ({X}{G}{G}, Discard this card: Put X +1/+1 counters on target creature.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrensRunHydra
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::reinforce_x(mana("{X}{G}{G}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
