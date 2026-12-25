// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Ebon Legion {B}
//! Creature — Vampire Knight, 1/2
//!
//! {2}{B}: This creature gets +3/+3 and gains deathtouch until end of turn.
//! At the beginning of your end step, if a player lost 4 or more life this turn, put a +1/+1
//! counter on this creature. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (unread d042c8a120b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheEbonLegion
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachPlayer,
                    &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
