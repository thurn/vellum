// Generated from the card store by `just card header`: notes go below the end marker.
//! West Wind Avatar {5}{G}{G}
//! Creature — Cat Spirit Avatar, 7/7
//!
//! Trample
//! Whenever this creature enters or attacks, you may sacrifice a token or a land. If you do, you
//! gain 3 life.
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAID_LIFE: Effect = may(
    you(),
    &sequence(&[
        sacrifice_chosen(
            you(),
            Filter::AnyOf(&[Filter::Token, Filter::Types(Types::LAND)]),
            1,
        ),
        if_then(Condition::Did, &gain_life(you(), 3)),
    ]),
);

pub static CARD: CardDef = Printed::WestWindAvatar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAID_LIFE),
        whenever_attacks(&PAID_LIFE).in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(2, "Disappear")])
    .card();
