// Generated from the card store by `just card header`: notes go below the end marker.
//! Westgate Regent {3}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! Ward—Discard a card. (Whenever this creature becomes the target of a spell or ability an
//! opponent controls, counter it unless that player discards a card.)
//! Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.
// End of the generated card header.
// Phase draft a23fe47bcdf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WestgateRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::part(&CostPart::discard(Filter::Any))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .card();
