// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lord of Pain {3}{B}{R}
//! Legendary Creature — Human Assassin, 5/5
//!
//! Menace
//! Your opponents can't gain life.
//! Whenever a player casts their first spell each turn, choose another target player. The Lord of
//! Pain deals damage equal to that spell's mana value to the chosen player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const ANOTHER_PLAYER: Filter = Filter::Whose(&Players::EachOther(&Players::ThatPlayer));

pub static CARD: CardDef = Printed::TheLordOfPain
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &Trigger::casts(Players::EachPlayer, Filter::Any).numbered(CastNumber::ByCaster(1)),
        )
        .target(&TargetSpec::one(TargetKind::Player, ANOTHER_PLAYER))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(Players::Target(SpecIx::new(0))),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORD: &str = Card::TheLordOfPain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Lord of Pain damages a player other than the caster")
                .battlefield(P0, &[LORD, Card::Island, Card::Island])
                .hand(P0, &[Prop::Vanilla])
                .actions(&[ME.casts(Prop::Vanilla), Resolve, THEM.life(18), ME.life(20)]),
        ];
}
