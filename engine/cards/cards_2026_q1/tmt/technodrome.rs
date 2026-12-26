// Generated from the card store by `just card header`: notes go below the end marker.
//! Technodrome {2}
//! Artifact Creature — Construct, 3/3
//!
//! Reach, trample
//! This creature can't attack or block unless its power is 6 or greater.
//! {T}, Sacrifice another artifact: Draw a card. Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 90a3831240dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Technodrome
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Power(Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(6),
        ))),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
        ]))
        .effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Stop]),
    ])
    .card();
