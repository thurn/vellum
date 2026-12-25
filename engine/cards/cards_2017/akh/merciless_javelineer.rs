// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Javelineer {2}{B}{R}
//! Creature — Minotaur Warrior, 4/2
//!
//! {2}, Discard a card: Put a -1/-1 counter on target creature. That creature can't block this
//! turn.
// End of the generated card header.
// Provisional (unread e878960769bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessJavelineer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::MinusOne, 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
