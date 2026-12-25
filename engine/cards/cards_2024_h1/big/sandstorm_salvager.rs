// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm Salvager {2}{G}
//! Creature — Human Artificer, 1/1
//!
//! When this creature enters, create a 3/3 colorless Golem artifact creature token.
//! {2}, {T}: Put a +1/+1 counter on each creature token you control. They gain trample until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::SandstormSalvager
    .abilities(&[
        when_enters(&create_tokens(you(), &GOLEM, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[creature(), Filter::Token, yours()])),
                CounterKind::PlusOne,
                1,
            ),
            modify(
                permanents(Filter::All(&[creature(), Filter::Token, yours()])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card()
    .creating(&[&GOLEM]);
