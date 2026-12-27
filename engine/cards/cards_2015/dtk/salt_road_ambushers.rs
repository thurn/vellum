// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Road Ambushers {3}{G}
//! Creature — Dog Warrior, 3/3
//!
//! Whenever another permanent you control is turned face up, if it's a creature, put two +1/+1
//! counters on it.
//! Megamorph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The permanent that was turned face up.
const IT: Objects = Objects::TriggeredOn;

pub static CARD: CardDef = Printed::SaltRoadAmbushers
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::TurnedFaceUp,
        Subject::Another(yours()),
    ))
    .only_if(&Condition::Is(IT, creature()))
    .effect(&add_counters(IT, CounterKind::PlusOne, 2))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{3}{G}{G}")))])
    .card();
