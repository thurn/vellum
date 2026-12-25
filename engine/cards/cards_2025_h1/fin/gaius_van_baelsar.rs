// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaius van Baelsar {2}{B}{B}
//! Legendary Creature — Human Soldier, 3/2
//!
//! When Gaius van Baelsar enters, choose one —
//! • Each player sacrifices a creature token of their choice.
//! • Each player sacrifices a nontoken creature of their choice.
//! • Each player sacrifices an enchantment of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaiusVanBaelsar
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::All(&[creature(), Filter::Token]), 1),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::All(&[creature(), nontoken()]), 1),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(each_player(), Filter::Types(Types::ENCHANTMENT), 1),
                &[],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAIUS: &str = Card::GaiusVanBaelsar;

    pub const SCENARIOS: &[Scenario] = &[
        // Gaius is the only nontoken creature, so its sacrifice is no choice, and the land
        // played after it asks the next question.
        Scenario::new("Gaius alone is sacrificed to its own second mode")
            .interaction(&[Card::BreedingPool])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[GAIUS, Card::BreedingPool])
            .actions(&[
                ME.casts(GAIUS),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.has(Zone::Graveyard, GAIUS, 1),
                ME.plays(Card::BreedingPool),
                ME.no(),
                ME.life(20),
            ]),
    ];
}
