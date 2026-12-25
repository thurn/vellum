// Generated from the card store by `just card header`: notes go below the end marker.
//! Charitable Levy {1}{W}
//! Enchantment
//!
//! Noncreature spells cost {1} more to cast.
//! Whenever a player casts a noncreature spell, put a collection counter on this enchantment. Then
//! if there are three or more collection counters on it, sacrifice it. If you do, draw a card, then
//! you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you do, draw a card, then you may search your library for a Plains card".
const REWARD: Effect = sequence(&[
    draw(you(), 1),
    may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Plains),
            Found::OntoBattlefieldTapped,
        ),
    ),
]);

const SACRIFICE: Effect = sequence(&[sacrifice(this()), if_then(if_you_do(), &REWARD)]);

pub static CARD: CardDef = Printed::CharitableLevy
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            noncreature(),
            SpellCost::More(1),
        )),
        Ability::triggered(&Trigger::casts(Players::EachPlayer, noncreature())).effect(&sequence(
            &[
                add_counters(this(), CounterKind::Collection, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Collection),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &SACRIFICE,
                ),
            ],
        )),
    ])
    .card();
