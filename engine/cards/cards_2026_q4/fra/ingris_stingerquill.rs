// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingris Stingerquill {B}{R}{R}
//! Legendary Creature — Elder Sphinx, 1/4
//!
//! Flying
//! Whenever a creature you control attacks, that creature deals 1 damage to each opponent.
//! {4}: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Then creatures you
//! control gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ingris Stingerquill
static CADET: CardDef = Token::Cadet.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::IngrisStingerquill
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&damage_from(
            that_card(),
            &Recipients::Players(each_opponent()),
            Amount::Fixed(1),
        )),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&sequence(&[
            create_tokens(you(), &CADET, 1),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).joined(&[Join::StopThen]),
    ])
    .card()
    .creating(&[&CADET]);
