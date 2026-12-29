// Generated from the card store by `just card header`: notes go below the end marker.
//! Graywater's Fixer {2}{B}{R}
//! Creature — Lizard Mercenary, 4/4
//!
//! Each outlaw creature card in your graveyard has encore {X}, where X is its mana value. (Exile it
//! and pay its encore cost: For each opponent, create a token copy that attacks that opponent this
//! turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate
//! only as a sorcery.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraywatersFixer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            creature(),
            Filter::OUTLAW,
            yours(),
            Filter::InZone(Zone::Graveyard),
        ])),
        condition: None,
        modifications: &[Modification::GrantEncoreForManaValue],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIXER: &str = Card::GraywatersFixer;
    const OUTLAW: &str = Card::OonasBlackguard;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Graywater's Fixer grants encore to outlaw creatures in your graveyard")
            .interaction(&[OUTLAW])
            .battlefield(P0, &[FIXER, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[OUTLAW])
            .actions(&[
                ME.activates_given(OUTLAW, 0),
                ME.has(Zone::Exile, OUTLAW, 1),
                Resolve,
                ME.controls(OUTLAW, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OUTLAW),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(OUTLAW, 0),
            ]),
        Scenario::new("Graywater's Fixer does not grant encore to non-outlaw creatures")
            .battlefield(
                P0,
                &[
                    FIXER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Mountain])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[ME.can_activate(Prop::Vanilla, false)]),
        Scenario::new("Graywater's Fixer in a graveyard does not grant encore to itself")
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Swamp, Card::Swamp],
            )
            .hand(P0, &[Card::Mountain])
            .graveyard(P0, &[FIXER])
            .actions(&[ME.can_activate(FIXER, false)]),
    ];
}
