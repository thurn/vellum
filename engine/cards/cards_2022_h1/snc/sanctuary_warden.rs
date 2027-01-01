// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctuary Warden {4}{W}{W}
//! Creature — Angel Soldier, 5/5
//!
//! Flying
//! This creature enters with two shield counters on it.
//! Whenever this creature enters or attacks, you may remove a counter from a creature or
//! planeswalker you control. If you do, draw a card and create a 1/1 green and white Citizen
//! creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN: CardDef = Token::CitizenToken.card();

const COUNTERED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    yours(),
    with_any_counter(),
]));

static REMOVE_TO_DRAW: Effect = if_then(
    Condition::Compare(
        Amount::Count(&COUNTERED),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    &sequence(&[
        may(
            you(),
            &sequence(&[
                choose_cards_among(you(), COUNTERED, 1),
                Effect::Counters(CounterEffect::RemoveCounters {
                    objects: those(),
                    kind: None,
                    count: Amount::Fixed(1),
                    up_to: false,
                }),
            ]),
        ),
        if_then(
            if_you_do(),
            &sequence(&[draw(you(), 1), create_tokens(you(), &CITIZEN, 1)]),
        ),
    ]),
);

pub static CARD: CardDef = Printed::SanctuaryWarden
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(2),
        )),
        when_enters(&REMOVE_TO_DRAW),
        whenever_attacks(&REMOVE_TO_DRAW).in_paragraph_before(),
    ])
    .card()
    .creating(&[&CITIZEN]);
