// Generated from the card store by `just card header`: notes go below the end marker.
//! Enigmatic Incarnation {2}{G}{U}
//! Enchantment
//!
//! At the beginning of your end step, you may sacrifice another enchantment. If you do, search your
//! library for a creature card with mana value equal to 1 plus the sacrificed enchantment's mana
//! value, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnigmaticIncarnation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::ENCHANTMENT)),
            ),
            if_then(
                Condition::Did,
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::Equal,
                            StatValue::Amount(&Amount::Plus(
                                1,
                                &Amount::ManaValue(Objects::Sacrificed),
                            )),
                        ),
                    ]),
                    Found::ThatCardOntoBattlefield,
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
