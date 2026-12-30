// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Strike {3}{W}
//! Instant
//!
//! All combat damage that would be dealt to you this turn by target unblocked creature is dealt to
//! its controller instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "All combat damage that would be dealt to you this turn by target unblocked creature".
const BY_TARGET_TO_YOU: &DamageMatch = &DamageMatch {
    source: Filter::OneOf(&Objects::Target(SpecIx::new(0))),
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::MirrorStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
        ))
        .effect(&Effect::ReplaceDamage {
            matching: BY_TARGET_TO_YOU,
            rewrite: Rewrite::RedirectAllToController,
            duration: Duration::EndOfTurn,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An unblocked attacker deals its combat damage to its own controller")
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .hand(P0, &[Card::MirrorStrike])
                .battlefield(P1, &[BEARS])
                .at(2, P1, TurnStep::PrecombatMain)
                .actions(&[
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(BEARS),
                    advance_to(2, TurnStep::DeclareBlockers),
                    THEM.passes(),
                    ME.casts(Card::MirrorStrike),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(20),
                    THEM.life(18),
                ]),
        ];
}
