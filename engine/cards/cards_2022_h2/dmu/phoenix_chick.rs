// Generated from the card store by `just card header`: notes go below the end marker.
//! Phoenix Chick {R}
//! Creature — Phoenix, 1/1
//!
//! Flying, haste
//! This creature can't block.
//! Whenever you attack with three or more creatures, you may pay {R}{R}. If you do, return this
//! card from your graveyard to the battlefield tapped and attacking with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::PhoenixChick
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(3),
        ))
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{R}{R}")),
            if_then(
                if_you_do(),
                &put_onto_battlefield(&PutOnto {
                    objects: this(),
                    under: None,
                    tapped: true,
                    linked: false,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
        ])),
    ])
    .card();
