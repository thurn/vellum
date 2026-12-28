// Generated from the card store by `just card header`: notes go below the end marker.
//! Overblaze {3}{R}
//! Instant — Arcane
//!
//! Each time target permanent would deal damage to a permanent or player this turn, it deals double
//! that damage to that permanent or player instead.
//! Splice onto Arcane {2}{R}{R} (As you cast an Arcane spell, you may reveal this card from your
//! hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Rewrite, SubtypeWord};

static ARCANE: Filter = Filter::SubtypeWord(SubtypeWord::new(Subtype::Arcane));

/// Damage that the target would deal to any permanent or player.
static BY_THE_TARGET: DamageMatch = DamageMatch {
    source: Filter::OneOf(&target()),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::Overblaze
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&Effect::ReplaceDamage {
                matching: &BY_THE_TARGET,
                rewrite: Rewrite::Multiply(2),
                duration: Duration::EndOfTurn,
            }),
        Ability::splice_onto(&ARCANE, mana("{2}{R}{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLAZE: &str = Card::Overblaze;
    const RAY: &str = Card::GlacialRay;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Glacial Ray's own 2 damage is not doubled: the source of that is the Ray.
        Scenario::new("Overblaze spliced onto Glacial Ray doubles its target's combat damage")
            .interaction(&[RAY])
            .battlefield(P0, &[Card::Mountain; 6])
            .permanents(P0, &[Permanent::new(BEARS), Permanent::new(Prop::Vanilla)])
            .hand(P0, &[RAY, BLAZE])
            .actions(&[
                ME.casts(RAY),
                ME.picks_up_to(BLAZE),
                ME.targets_player(THEM),
                ME.targets(BEARS),
                Resolve,
                THEM.life(18),
                ME.has(Zone::Hand, BLAZE, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(12),
            ]),
        Scenario::new("Overblaze doubles the combat damage of its target")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    BEARS,
                ],
            )
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
    ];
}
