// Generated from the card store by `just card header`: notes go below the end marker.
//! Sin, Spira's Punishment {4}{B}{G}{U}
//! Legendary Creature — Leviathan Avatar, 7/7
//!
//! Flying
//! Whenever Sin enters or attacks, exile a permanent card from your graveyard at random, then
//! create a tapped token that's a copy of that card. If the exiled card is a land card, repeat this
//! process.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static EXILE_AT_RANDOM: Effect = sequence(&[
    choose_at_random(cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    exile(those()),
]);
static TOKEN_COPY: Effect = create_copies_arriving(
    you(),
    those(),
    Amount::Fixed(1),
    None,
    &Arrival {
        tapped: true,
        ..Arrival::NONE
    },
);
// The land question is about the exiled card, not the token made of it, so it is asked before
// the token is made: a land repeats after making its token, and the card that ends the process
// gets its token after the loop.
static EXILE_AND_COPY: Effect = sequence(&[
    repeat_while_then(
        you(),
        &EXILE_AT_RANDOM,
        &Condition::Is(those(), land()),
        &TOKEN_COPY,
    ),
    TOKEN_COPY,
]);

pub static CARD: CardDef = Printed::SinSpirasPunishment
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&EXILE_AND_COPY)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIN: &str = Card::SinSpirasPunishment;

    pub const SCENARIOS: &[Scenario] = &[
        // Both land cards get a token and another pass, which ends when the graveyard is empty.
        Scenario::new("Sin repeats after each land card")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SIN])
            .graveyard(P0, &[Card::Mountain, Card::Plains])
            .actions(&[
                ME.casts(SIN),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Card::Mountain, 1),
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.controls(Card::Mountain, 1),
                ME.controls(Card::Plains, 1),
            ]),
        // A card that is not a land gets its token, and the process ends there.
        Scenario::new("Sin makes one token of a creature card")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SIN])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SIN),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
