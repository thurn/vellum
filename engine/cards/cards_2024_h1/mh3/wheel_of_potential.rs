// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Potential {2}{R}
//! Sorcery
//!
//! You get {E}{E}{E} (three energy counters), then you may pay any amount of {E}.
//! Each player may exile their hand and draw a number of cards equal to the amount of {E} paid this
//! way. If seven or more {E} was paid this way, you may play cards you own exiled this way until
//! the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each player in turn order says whether to exile their hand, and one who does exiles it and
/// draws. An empty hand may be exiled too. The permission is given before each draw, while
/// "those" are still the cards just exiled.
pub static CARD: CardDef = Printed::WheelOfPotential
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_player_counters(you(), CounterKind::Energy, 3),
        may_pay_any_counters(you(), CounterKind::Energy),
        for_each_player(
            each_player(),
            &may(
                that_player(),
                &sequence(&[
                    exile(hand_of(&that_player())),
                    if_then(
                        Condition::Compare(
                            Amount::Paid(PaidAmount::CountersPaid),
                            Comparison::AtLeast,
                            Amount::Fixed(7),
                        ),
                        &permit_cast(
                            you(),
                            Objects::Matching(&Objects::Those, Filter::Owned(&Players::You)),
                            Duration::EndOfYourNextTurn,
                            CastTerms::PLAIN.played(),
                        ),
                    ),
                    Effect::Draw {
                        player: that_player(),
                        count: Amount::Paid(PaidAmount::CountersPaid),
                    },
                ]),
            ),
        ),
    ]))])
    .card();
