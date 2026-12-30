// Generated from the card store by `just card header`: notes go below the end marker.
//! Feasting Hobbit {1}{G}
//! Creature — Halfling Citizen, 2/2
//!
//! Devour Food 3 (As this creature enters, you may sacrifice any number of Foods. It enters with
//! three times that many +1/+1 counters on it.)
//! Creatures with power less than this creature's power can't block it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOODS: Filter = Filter::Subtype(Subtype::Food);
static DEVOUR_FOOD: Replacement = Replacement::devour(3, &FOODS);

pub static CARD: CardDef = Printed::FeastingHobbit
    .abilities(&[
        Ability::devour_filtered(&DEVOUR_FOOD),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
