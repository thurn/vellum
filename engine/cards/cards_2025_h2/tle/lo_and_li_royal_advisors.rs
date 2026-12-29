// Generated from the card store by `just card header`: notes go below the end marker.
//! Lo and Li, Royal Advisors {2}{B}{B}
//! Legendary Creature — Human Advisor, 3/3
//!
//! Whenever an opponent discards a card or mills one or more cards, put a +1/+1 counter on each
//! Advisor you control.
//! {2}{U/B}: Target player mills four cards. (They put the top four cards of their library into
//! their graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVISOR_COUNTER: Effect = add_counters(
    permanents(Filter::All(&[
        Filter::Subtype(Subtype::Advisor),
        Filter::Whose(&Players::You),
    ])),
    CounterKind::PlusOne,
    1,
);

pub static CARD: CardDef = Printed::LoAndLiRoyalAdvisors
    .abilities(&[
        Ability::triggered(&const { Trigger::discards(Players::EachOpponent) })
            .effect(&ADVISOR_COUNTER),
        Ability::triggered(&const { Trigger::mills_batch(Players::EachOpponent) })
            .effect(&ADVISOR_COUNTER)
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{U/B}{2}")))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
    ])
    .card();
