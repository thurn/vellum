// Generated from the card store by `just card header`: notes go below the end marker.
//! Cantankerous Keepers {5}{G}
//! Creature — Elf Soldier, 4/3
//!
//! Affinity for Elves (This spell costs {1} less to cast for each Elf you control.)
//! When this creature enters, mill four cards, then put all Elf cards from among them into your
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ]))));
const ELVES_MILLED: Objects = matching(&Objects::Those, Filter::Subtype(Subtype::Elf));

pub static CARD: CardDef = Printed::CantankerousKeepers
    .abilities(&[
        Ability::affinity(&AFFINITY),
        when_enters(&sequence(&[mill(you(), 4), return_to_hand(ELVES_MILLED)])),
    ])
    .card();
