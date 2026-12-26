// Generated from the card store by `just card header`: notes go below the end marker.
//! Intermediate Chirography {1}{B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, create a 2/1 white and black Inkling creature token with flying.
//! {1}{B}: Level 2
//! Whenever you lose life for the first time each turn, put a +1/+1 counter on target creature you
//! control.
//! {2}{B}: Level 3
//! At the beginning of each end step, if a modified creature died under your control this turn,
//! create a 2/1 white and black Inkling creature token with flying. (Equipment, Auras you control,
//! and counters are modifications.)
// End of the generated card header.
// Provisional (unread bc480376eac7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Intermediate Chirography
static INKLING: CardDef = Token::InklingTokenWb21.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::IntermediateChirography
    .abilities(&[
        when_enters(&create_tokens(you(), &INKLING, 1)),
        Ability::level(2, Cost::mana(mana("{1}{B}"))),
        Ability::triggered(&const { Trigger::loses_life(Players::You) })
            .first_time_each_turn()
            .at_class_level(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(3, Cost::mana(mana("{2}{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::died(&Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Modified,
                    ]))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .at_class_level(3)
            .effect(&create_tokens(you(), &INKLING, 1)),
    ])
    .card()
    .creating(&[&INKLING]);
