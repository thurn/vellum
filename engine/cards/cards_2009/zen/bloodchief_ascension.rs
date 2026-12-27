// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodchief Ascension {B}
//! Enchantment
//!
//! At the beginning of each end step, if an opponent lost 2 or more life this turn, you may put a
//! quest counter on this enchantment. (Damage causes loss of life.)
//! Whenever a card is put into an opponent's graveyard from anywhere, if this enchantment has three
//! or more quest counters on it, you may have that player lose 2 life. If you do, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodchiefAscension
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::triggered(
            &Trigger::put_into_graveyard_from(ZoneSet::ALL, vellum_card::Subject::A(Filter::Any))
                .whose(Players::EachOpponent),
        )
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Quest),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&sequence(&[
            may(you(), &lose_life(that_player(), 2)),
            if_then(if_you_do(), &gain_life(you(), 2)),
        ])),
    ])
    .card();
