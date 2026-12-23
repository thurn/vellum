// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterbender Ascension {1}{U}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, put a quest counter on this
//! enchantment. Then if it has four or more quest counters on it, draw a card.
//! Waterbend {4}: Target creature can't be blocked this turn. (While paying a waterbend cost, you
//! can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::WaterbenderAscension
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Quest),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &draw(you(), 1),
            ),
        ])),
        Ability::activated(Cost::of(ManaCost::generic(4), &[CostPart::waterbend(4)]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
