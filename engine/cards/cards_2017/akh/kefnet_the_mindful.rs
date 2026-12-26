// Generated from the card store by `just card header`: notes go below the end marker.
//! Kefnet the Mindful {2}{U}
//! Legendary Creature — God, 5/5
//!
//! Flying, indestructible
//! Kefnet can't attack or block unless you have seven or more cards in hand.
//! {3}{U}: Draw a card, then you may return a land you control to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::KefnetTheMindful
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
