// Generated from the card store by `just card header`: notes go below the end marker.
//! Reciprocate {W}
//! Instant
//!
//! Exile target creature that dealt damage to you this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reciprocate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::DealtDamageToYouThisTurn,
        ])))
        .effect(&exile(target()))])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::Reciprocate;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Reciprocate exiles the creature that attacked and damaged its caster")
                .at(2, P1, TurnStep::BeginningOfCombat)
                .hand(P0, &[SPELL])
                .battlefield(P0, &[Card::Plains])
                .battlefield(P1, &[BEARS])
                .actions(&[
                    THEM.attacks_with(BEARS),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.passes(),
                    ME.casts(SPELL),
                    THEM.has(Zone::Exile, BEARS, 1),
                ]),
        ];
}
