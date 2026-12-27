// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to the Kindred {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may look at the top five cards of your library. If you do,
//! you may put a creature card that shares a creature type with enchanted creature from among them
//! onto the battlefield, then you put the rest of those cards on the bottom of your library in any
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KINDRED: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        creature(),
        Filter::SharesCreatureTypeWithObjects(&Objects::AttachedTo),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::CallToTheKindred
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &dig_choose(you(), 5, &KINDRED, LibraryRest::Bottom(LibraryOrder::Any)),
        )),
    ])
    .card();
