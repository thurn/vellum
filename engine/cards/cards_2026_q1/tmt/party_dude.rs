// Generated from the card store by `just card header`: notes go below the end marker.
//! Party Dude {G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, each player creates a Food token.
//! {1}{G}: Level 2
//! Whenever an artifact an opponent controls is put into a graveyard from the battlefield, draw a
//! card.
//! {4}{G}: Level 3
//! Whenever one or more of your opponents are attacked, up to one target attacking creature gets
//! +X/+X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

const OPPONENTS_ARTIFACT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

const CARDS_IN_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));

pub static CARD: CardDef = Printed::PartyDude
    .abilities(&[
        when_enters(&create_tokens(each_player(), &FOOD, 1)),
        Ability::level(2, Cost::mana(mana("{1}{G}"))),
        Ability::triggered(&OPPONENTS_ARTIFACT_DIES)
            .at_class_level(2)
            .effect(&draw(you(), 1)),
        Ability::level(3, Cost::mana(mana("{4}{G}"))),
        Ability::triggered(&Trigger::your_opponents_are_attacked())
            .at_class_level(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(&CARDS_IN_HAND, &CARDS_IN_HAND)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FOOD]);
