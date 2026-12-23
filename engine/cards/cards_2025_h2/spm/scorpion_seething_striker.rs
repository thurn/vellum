// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorpion, Seething Striker {3}{B}
//! Legendary Creature — Scorpion Human Villain, 3/3
//!
//! Deathtouch
//! At the beginning of your end step, if a creature died this turn, target creature you control
//! connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1
//! counter on that creature.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorpionSeethingStriker
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::Connive {
                objects: target(),
                count: Amount::Fixed(1),
            })),
    ])
    .card();
