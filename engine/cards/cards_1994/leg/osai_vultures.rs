// Generated from the card store by `just card header`: notes go below the end marker.
//! Osai Vultures {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! At the beginning of each end step, if a creature died this turn, put a carrion counter on this
//! creature.
//! Remove two carrion counters from this creature: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 34abbda29f66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OsaiVultures
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::Carrion, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Carrion,
            2,
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
