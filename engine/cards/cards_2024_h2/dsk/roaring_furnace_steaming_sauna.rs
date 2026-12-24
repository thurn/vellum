// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaring Furnace {1}{R}
//! Enchantment — Room
//!
//! When you unlock this door, this Room deals damage equal to the number of cards in your hand to
//! target creature an opponent controls.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Steaming Sauna {3}{U}{U}
//! Enchantment — Room
//!
//! You have no maximum hand size.
//! At the beginning of your end step, draw a card.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::RoaringFurnaceSteamingSauna,
    &halves(
        Printed::RoaringFurnace.abilities(&[when_unlocked(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))]),
        Printed::SteamingSauna.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&draw(you(), 1)),
        ]),
    ),
));
