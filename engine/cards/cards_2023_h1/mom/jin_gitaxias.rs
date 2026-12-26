// Generated from the card store by `just card header`: notes go below the end marker.
//! Jin-Gitaxias {3}{U}{U}
//! Legendary Creature — Phyrexian Praetor, 5/5
//!
//! Ward {2}
//! Whenever you cast a noncreature spell with mana value 3 or greater, draw a card.
//! {3}{U}: Exile Jin-Gitaxias, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery and only if you have seven or more cards in hand.
//!
//! The Great Synthesis
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Draw cards equal to the number of cards in your hand. You have no maximum hand size for as
//! long as you control this Saga.
//! II — Return all non-Phyrexian creatures to their owners' hands.
//! III — You may cast any number of spells from your hand without paying their mana costs. Exile
//! this Saga, then return it to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JinGitaxias,
    PrintedShape::JinGitaxias,
    &[
        Printed::JinGitaxias.abilities(&[
            Ability::ward(Cost::mana(mana("{2}"))),
            Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::All(&[noncreature(), mana_value_at_least(3)]),
            ))
            .effect(&draw(you(), 1)),
            Ability::activated(Cost::mana(mana("{U}{3}")))
                .as_a_sorcery()
                .only_if(&Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ))
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::TheGreatSynthesis.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                        when: When::AsUsual,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
            ])),
            Ability::chapter(2).effect(&return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Phyrexian)),
            ])))),
            Ability::chapter(3).effect(&sequence(&[
                Effect::MayCast {
                    player: you(),
                    card: hand_of(&Players::You),
                    terms: &CastTerms::FREE,
                    free_below: None,
                    copy: false,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: true,
                    instead: None,
                },
                exile(this()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
        ]),
    ],
);
