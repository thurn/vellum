// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Gold Dragon {5}{W}{W}
//! Creature — Elder Dragon, 7/10
//!
//! Flying
//! Whenever this creature deals combat damage to a player, roll a d20. You create a number of 1/1
//! blue Faerie Dragon creature tokens with flying equal to the result.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE_DRAGON: CardDef = Token::FaerieDragonToken.keywords(Keywords::FLYING).card();

static ROLL_AND_CREATE: Effect = Effect::each_rolls_d(
    Players::You,
    20,
    &[create_tokens_arriving(
        you(),
        &FAERIE_DRAGON,
        Amount::ThatMany,
        Arrival::NONE,
    )],
);

pub static CARD: CardDef = Printed::AncientGoldDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&ROLL_AND_CREATE),
    ])
    .card()
    .creating(&[&FAERIE_DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::AncientGoldDragon;
    const FAERIE: &str = "Faerie Dragon Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Combat damage makes as many Faerie Dragons as the roll")
            .rolls(&[3])
            .battlefield(P0, &[DRAGON])
            .actions(&[
                ME.attacks_with(DRAGON),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(13),
                ME.controls(FAERIE, 3),
            ]),
        Scenario::new("With Pixie Guide only the higher roll makes Faerie Dragons")
            .interaction(&[Card::PixieGuide])
            .rolls(&[5, 2])
            .battlefield(P0, &[DRAGON, Card::PixieGuide])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.controls(FAERIE, 5),
            ]),
        Scenario::new("Two Gold Dragons roll separately for their triggers")
            .rolls(&[2, 3])
            .battlefield(P0, &[DRAGON, DRAGON])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.attacks_with(DRAGON),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.controls(FAERIE, 2),
                Resolve,
                ME.controls(FAERIE, 5),
            ]),
    ];
}
