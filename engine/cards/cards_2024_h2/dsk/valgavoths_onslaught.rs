// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth's Onslaught {X}{X}{G}
//! Sorcery
//!
//! Manifest dread X times, then put X +1/+1 counters on each of those creatures. (To manifest
//! dread, look at the top two cards of your library, then put one onto the battlefield face down as
//! a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if
//! it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValgavothsOnslaught
    .abilities(&[Ability::spell().effect(&sequence(&[
        do_times(&Amount::X, &manifest_dread(you())),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::X,
        },
    ]))])
    .card();
