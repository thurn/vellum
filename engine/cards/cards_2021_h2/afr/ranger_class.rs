// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger Class {1}{G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, create a 2/2 green Wolf creature token.
//! {1}{G}: Level 2
//! Whenever you attack, put a +1/+1 counter on target attacking creature.
//! {3}{G}: Level 3
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Ranger Class
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::RangerClass
    .abilities(&[
        when_enters(&create_tokens(you(), &WOLF, 1)),
        Ability::level(2, Cost::mana(mana("{1}{G}"))),
        Ability::triggered(&Trigger::attack(Players::You))
            .at_class_level(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::level(3, Cost::mana(mana("{3}{G}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        })
        .at_class_level(3),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .at_class_level(3),
    ])
    .card()
    .creating(&[&WOLF]);
