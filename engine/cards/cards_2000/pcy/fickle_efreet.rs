// Generated from the card store by `just card header`: notes go below the end marker.
//! Fickle Efreet {3}{R}
//! Creature — Efreet, 5/2
//!
//! Whenever this creature attacks or blocks, flip a coin at end of combat. If you lose the flip, an
//! opponent gains control of this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


static AT_END_OF_COMBAT: Effect = delay(2);

static FLIP: Effect = sequence(&[
    flip_coin(you()),
    if_then(
        if_you_lose_the_flip(),
        &sequence(&[
            choose_value(you(), ChosenKind::Opponent),
            modify(
                this(),
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::FickleEfreet
    .abilities(&[
        whenever_attacks(&AT_END_OF_COMBAT),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&AT_END_OF_COMBAT)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&FLIP),
    ])
    .card();
