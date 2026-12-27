// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Ancient Lore {4}{G}
//! Creature — Human Shaman Werewolf, */*
//!
//! Sage of Ancient Lore's power and toughness are each equal to the number of cards in your hand.
//! When this creature enters, draw a card.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Werewolf of Ancient Hunger
//! Creature — Werewolf, */*
//!
//! Vigilance, trample
//! Werewolf of Ancient Hunger's power and toughness are each equal to the total number of cards in
//! all players' hands.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SageOfAncientLore,
    PrintedShape::SageOfAncientLore,
    &[
        Printed::SageOfAncientLore.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[pt_are(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Count(&hand_of(&Players::You)),
                )],
            }),
            Ability::triggered(&Trigger::ENTERS).effect(&draw(you(), 1)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::WerewolfOfAncientHunger
            .keywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(
                        &Amount::Count(&hand_of(&Players::EachPlayer)),
                        &Amount::Count(&hand_of(&Players::EachPlayer)),
                    )],
                }),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Most(
                            Players::EachPlayer,
                            &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(2),
                    ))
                    .effect(&transform(this())),
            ]),
    ],
);
