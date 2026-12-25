// Generated from the card store by `just card header`: notes go below the end marker.
//! Prairie Dog {1}{W}
//! Creature — Squirrel, 2/2
//!
//! Lifelink
//! At the beginning of your end step, if you haven't cast a spell from your hand this turn, put a
//! +1/+1 counter on this creature.
//! {4}{W}: Until end of turn, if you would put one or more +1/+1 counters on a creature you
//! control, put that many plus one +1/+1 counters on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you haven't cast a spell from your hand this turn".
const NONE_FROM_HAND: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::PrairieDog
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&NONE_FROM_HAND)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&replace_until(
            &Replacement::counters_you_put_on(
                &creature_you_control(),
                CounterKind::PlusOne,
                Rewrite::Plus(1),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();
