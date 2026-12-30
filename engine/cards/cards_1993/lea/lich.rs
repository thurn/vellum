// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich {B}{B}{B}{B}
//! Enchantment
//!
//! As this enchantment enters, you lose life equal to your life total.
//! You don't lose the game for having 0 or less life.
//! If you would gain life, draw that many cards instead.
//! Whenever you're dealt damage, sacrifice that many nontoken permanents. If you can't, you lose
//! the game.
//! When this enchantment is put into a graveyard from the battlefield, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN: Filter = Filter::All(&[Filter::Not(&Filter::Token), yours()]);

pub static CARD: CardDef = Printed::Lich
    .abilities(&[
        Ability::replacing(&Replacement::loses_life_as_enters(&Amount::Life(
            Players::You,
        ))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::draws_instead_of_gaining(Players::You)),
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(NONTOKEN)),
                Comparison::AtLeast,
                Amount::Carried,
            ),
            &Effect::SacrificeChosen {
                player: you(),
                filter: Filter::Not(&Filter::Token),
                count: Amount::Carried,
                distinct_types: Types::NONE,
                other: false,
            },
            &lose_game(you()),
        )),
        Ability::triggered(&Trigger::DIES).effect(&lose_game(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Lightning Bolt does 3 damage.
        Scenario::new("you lose your life as it enters and play on at 0 life")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Lich])
            .actions(&[
                ME.casts(Card::Lich),
                Resolve,
                ME.life(0),
                ME.controls(Card::Lich, 1),
            ]),
        Scenario::new("you sacrifice a nontoken permanent for each damage you are dealt")
            .battlefield(
                P0,
                &[
                    Card::Lich,
                    Card::Forest,
                    Card::Island,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                ME.picks(Card::Forest),
                ME.picks(Card::Island),
                ME.picks(Card::Plains),
                ME.controls(Card::Lich, 1),
                ME.controls(Card::Swamp, 1),
            ]),
        Scenario::new("you lose the game with too few permanents to sacrifice")
            .battlefield(P0, &[Card::Lich, Card::Forest])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                wins(THEM),
            ]),
    ];
}
