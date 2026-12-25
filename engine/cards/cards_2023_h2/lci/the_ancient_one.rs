// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ancient One {U}{B}
//! Legendary Creature — Spirit God, 8/8
//!
//! Descend 8 — The Ancient One can't attack or block unless there are eight or more permanent cards
//! in your graveyard.
//! {2}{U}{B}: Draw a card, then discard a card. When you discard a card this way, target player
//! mills cards equal to its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DESCEND_8: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::TheAncientOne
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&DESCEND_8)),
        Ability::activated(Cost::mana(mana("{2}{U}{B}"))).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            reflexive_carrying(
                Condition::Compare(
                    Amount::Count(&Objects::Those),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                2,
                &Amount::ManaValue(Objects::Those),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Carried,
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Descend 8")])
    .card();
