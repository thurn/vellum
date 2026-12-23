// Generated from the card store by `just card header`: notes go below the end marker.
//! Ran and Shaw {3}{R}{R}
//! Legendary Creature — Dragon, 4/4
//!
//! Flying, firebending 2
//! When Ran and Shaw enter, if you cast them and there are three or more Dragon and/or Lesson cards
//! in your graveyard, create a token that's a copy of Ran and Shaw, except it's not legendary.
//! {3}{R}: Dragons you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGONS_AND_LESSONS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Dragon),
    Filter::Subtype(Subtype::Lesson),
]);

pub static CARD: CardDef = Printed::RanAndShaw
    .keywords(Keywords::FLYING)
    .abilities(&[
        firebending(2),
        when_enters(&create_copy_except(you(), this(), ExceptIx::new(0))).only_if(&Condition::All(
            &[
                Condition::Cast(Objects::This),
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        DRAGONS_AND_LESSONS,
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
            ],
        )),
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
