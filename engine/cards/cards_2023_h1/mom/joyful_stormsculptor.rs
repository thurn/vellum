// Generated from the card store by `just card header`: notes go below the end marker.
//! Joyful Stormsculptor {3}{U}{R}
//! Creature — Human Shaman, 2/3
//!
//! When this creature enters, create two 1/1 blue and red Elemental creature tokens.
//! Whenever you cast a spell that has convoke, this creature deals 1 damage to each opponent and
//! each battle they protect.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = Printed::JoyfulStormsculptor
    .abilities(&[
        when_enters(&create_tokens(you(), &ELEMENTAL, 2)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Keywords(Keywords::CONVOKE),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::BATTLE),
                    Filter::ProtectedBy(&Players::EachOpponent),
                ])),
            ),
            amount: Amount::Fixed(1),
        }),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAMAN: &str = Card::JoyfulStormsculptor;
    const BOOST: &str = Card::AerialBoost;
    const MINE: &str = Card::InvasionOfErgamon;
    const THEIRS: &str = Card::InvasionOfDominaria;

    const ENGINEER: &str = Card::ChiefEngineer;
    const ARTIFACT: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        // Ornithopter prints no convoke: Chief Engineer gives it to the spell.
        Scenario::new("a spell another card gives convoke deals damage")
            .interaction(&[ENGINEER])
            .battlefield(P0, &[SHAMAN, ENGINEER])
            .hand(P0, &[ARTIFACT])
            .actions(&[ME.casts(ARTIFACT), Resolve, THEM.life(19), ME.life(20)]),
        Scenario::new("a spell without convoke deals no damage")
            .battlefield(P0, &[SHAMAN])
            .hand(P0, &[ARTIFACT])
            .actions(&[ME.casts(ARTIFACT), Resolve, THEM.life(20)]),
        // Each Siege is protected by an opponent of its controller.
        Scenario::new("only the battle an opponent protects is dealt damage")
            .interaction(&[BOOST, MINE, THEIRS])
            .battlefield(P0, &[SHAMAN, Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(MINE)])
            .permanents(P1, &[Permanent::new(THEIRS)])
            .hand(P0, &[BOOST])
            .actions(&[
                ME.casts(BOOST),
                ME.answers(DecisionKind::ManaPayment, Pick::Done),
                Resolve,
                THEM.life(19),
                ME.life(20),
                ME.counters(MINE, CounterKind::Defense, 4),
                THEM.counters(THEIRS, CounterKind::Defense, 5),
            ]),
    ];
}
