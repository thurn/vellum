// Generated from the card store by `just card header`: notes go below the end marker.
//! Builder's Talent {1}{W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, create a 0/4 white Wall creature token with defender.
//! {W}: Level 2
//! Whenever one or more noncreature, nonland permanents you control enter, put a +1/+1 counter on
//! target creature you control.
//! {4}{W}: Level 3
//! When this Class becomes level 3, return target noncreature, nonland permanent card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::BuildersTalent
    .abilities(&[
        when_enters(&create_tokens(you(), &WALL, 1)),
        Ability::level(2, Cost::mana(mana("{W}"))),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    yours(),
                ])),
            )
            .batched(),
        )
        .at_class_level(2)
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(3, Cost::mana(mana("{4}{W}"))),
        Ability::becomes_class_level::<3>()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                yours(),
            ])))
            .effect(&return_to_battlefield(target())),
    ])
    .card()
    .creating(&[&WALL]);
