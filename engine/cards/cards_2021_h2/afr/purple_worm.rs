// Generated from the card store by `just card header`: notes go below the end marker.
//! Purple Worm {5}{G}{G}
//! Creature — Worm, 8/7
//!
//! This spell costs {2} less to cast if a creature died this turn.
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (unread 63b0cebf276c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurpleWorm
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::ward(Cost::mana(mana("{2}"))),
    ])
    .card();
