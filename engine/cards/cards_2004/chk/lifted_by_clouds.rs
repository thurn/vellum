// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifted by Clouds {2}{U}
//! Instant — Arcane
//!
//! Target creature gains flying until end of turn.
//! Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::LiftedByClouds
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{1}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLICED: &str = Card::LiftedByClouds;
    const RAY: &str = Card::GlacialRay;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Lifted by Clouds spliced onto Glacial Ray lets its target fly past a blocker",
    )
    .interaction(&[RAY])
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Mountain,
            Card::Island,
            Card::Island,
            CREATURE,
        ],
    )
    .hand(P0, &[RAY, SPLICED])
    .battlefield(P1, &[CREATURE])
    .actions(&[
        ME.casts(RAY),
        ME.picks_up_to(SPLICED),
        ME.targets_player(THEM),
        ME.targets(CREATURE),
        Resolve,
        THEM.life(18),
        ME.has(Zone::Hand, SPLICED, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(CREATURE),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(16),
    ])];
}
