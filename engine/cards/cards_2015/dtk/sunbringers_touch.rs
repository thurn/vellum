// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbringer's Touch {2}{G}{G}
//! Sorcery
//!
//! Bolster X, where X is the number of cards in your hand. Each creature you control with a +1/+1
//! counter on it gains trample until end of turn. (To bolster X, choose a creature with the least
//! toughness among creatures you control and put X +1/+1 counters on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbringersTouch
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::Bolster {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
