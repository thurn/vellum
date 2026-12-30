// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Fugue {3}{R}
//! Enchantment — Aura
//!
//! Enchant permanent
//! When this Aura enters and at the beginning of your upkeep, gain control of enchanted permanent
//! until end of turn. Untap that permanent. It gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEIZE: Effect = sequence(&[
    modify(
        Objects::AttachedTo,
        &[Modification::Control],
        Duration::EndOfTurn,
    ),
    Effect::Untap(Objects::AttachedTo),
    modify(
        Objects::AttachedTo,
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::FrenziedFugue
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        when_enters(&SEIZE),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&SEIZE)
            .in_paragraph_before(),
    ])
    .card();
