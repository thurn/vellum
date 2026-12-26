// Generated from the card store by `just card header`: notes go below the end marker.
//! Force of Rage {1}{R}{R}
//! Instant
//!
//! If it's not your turn, you may exile a red card from your hand rather than pay this spell's mana
//! cost.
//! Create two 3/1 red Elemental creature tokens with trample and haste. Sacrifice those tokens at
//! the beginning of your next upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Force of Rage
static ELEMENTAL: CardDef = Token::ElementalTokenR31
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::ForceOfRage
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 2),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .casting(&[CastingOption::alternative_if(
        &Condition::Not(&Condition::TurnOf(Players::You)),
        ManaCost::NONE,
        &[CostPart::exile(1, Zone::Hand, Filter::Colors(Colors::RED))],
    )])
    .card()
    .creating(&[&ELEMENTAL]);
