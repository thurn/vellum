// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Mastery {3}{B}{B}{B}
//! Legendary Enchantment
//!
//! Hexproof
//! You can't lose the game.
//! Whenever you gain life, draw that many cards.
//! Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from
//! your hand or graveyard.
//! When Lich's Mastery leaves the battlefield, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsMastery
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
        Ability::triggered(&const { Trigger::loses_life(Players::You) }).effect(&Effect::Repeat {
            player: you(),
            body: &Effect::Choice(ChoiceEffect::ExileOneOfOwn {
                player: Players::You,
                zones: ZoneSet::BATTLEFIELD
                    .union(ZoneSet::HAND)
                    .union(ZoneSet::GRAVEYARD),
            }),
            stop: Stop::Times(&Amount::Carried),
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_game(you())),
    ])
    .wordings(&[Wording::of(2).says_you()])
    .card();
