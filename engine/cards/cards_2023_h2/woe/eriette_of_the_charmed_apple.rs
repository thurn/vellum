// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette of the Charmed Apple {1}{W}{B}
//! Legendary Creature — Human Warlock, 2/4
//!
//! Each creature that's enchanted by an Aura you control can't attack you or planeswalkers you
//! control.
//! At the beginning of your end step, each opponent loses X life and you gain X life, where X is
//! the number of Auras you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Auras you control", counted as the ability resolves, those that enchant no
/// creature among them.
const YOUR_AURAS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    yours(),
])));

pub static CARD: CardDef = Printed::ErietteOfTheCharmedApple
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::EnchantedByYou,
            ]))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: YOUR_AURAS,
                },
                Effect::GainLife {
                    player: you(),
                    amount: YOUR_AURAS,
                },
            ])),
    ])
    .card();
