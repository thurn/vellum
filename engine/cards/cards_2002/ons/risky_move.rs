// Generated from the card store by `just card header`: notes go below the end marker.
//! Risky Move {3}{R}{R}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player gains control of this enchantment.
//! When you gain control of this enchantment from another player, choose a creature you control and
//! an opponent. Flip a coin. If you lose the flip, that opponent gains control of that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "That creature" is the chosen one, which the coin flip leaves as [`Objects::Each`].
const FLIP_FOR_IT: Effect = Effect::ForEachObject {
    objects: Objects::Those,
    effect: &sequence(&[
        flip_coin(you()),
        if_then(
            if_you_lose_the_flip(),
            &modify(
                Objects::Each,
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ),
    ]),
};

/// "Choose a creature you control". With none, the coin is flipped all the same.
const CHOOSE_AND_FLIP: Effect = if_else(
    exists(&permanents(creature_you_control())),
    &sequence(&[
        choose(
            you(),
            permanents(creature_you_control()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        FLIP_FOR_IT,
    ]),
    &flip_coin(you()),
);

pub static CARD: CardDef = Printed::RiskyMove
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&modify(
            this(),
            &[Modification::ControlBy(&Players::ThatPlayer)],
            Duration::Indefinite,
        )),
        Ability::triggered(&Trigger::control_changes(
            Subject::This,
            Players::You,
            Players::EachOpponent,
        ))
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Opponent),
            CHOOSE_AND_FLIP,
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Risky Move passes to the upkeep player, who then risks a creature")
                .battlefield(P0, &[Card::RiskyMove])
                .battlefield(P1, &[Card::GrizzlyBears])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    THEM.controls(Card::RiskyMove, 1),
                    Resolve,
                    THEM.controls(Card::GrizzlyBears, 1),
                ]),
        ];
}
