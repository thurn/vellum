// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Reflexes {1}{R}
//! Enchantment — Aura
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! Enchant creature
//! Enchanted creature gets +1/+0 and has first strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningReflexes
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REFLEXES: &str = Card::LightningReflexes;

    /// Casts it when a sorcery couldn't be cast, as its own text allows.
    const FLASHED: Action = Action::Cast {
        player: P0,
        card: REFLEXES,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lightning Reflexes cast as a sorcery could be stays after the cleanup step")
            .hand(P0, &[REFLEXES])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Prop::Vanilla])
            .actions(&[
                ME.casts(REFLEXES),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(REFLEXES, 1),
            ]),
        Scenario::new("Lightning Reflexes cast on another player's turn goes in its cleanup step")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[REFLEXES])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Prop::Vanilla])
            .actions(&[
                FLASHED,
                advance_to(2, TurnStep::End),
                stack(0),
                ME.pt(Prop::Vanilla, 3, 1),
                advance_to(2, TurnStep::Cleanup),
                stack(1),
                ME.controls(REFLEXES, 1),
                Resolve,
                ME.has(Zone::Graveyard, REFLEXES, 1),
                ME.pt(Prop::Vanilla, 2, 1),
                // Another cleanup step follows, and then the next turn.
                advance_to(3, TurnStep::PrecombatMain),
            ]),
        Scenario::new("Lightning Reflexes cast above a spell in your main phase is sacrificed")
            .hand(P0, &[Prop::Vanilla, REFLEXES])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Island, Card::Island],
            )
            .permanents(P0, &[Permanent::new(Prop::Flier)])
            .actions(&[
                ME.casts(Prop::Vanilla),
                FLASHED,
                Resolve,
                Resolve,
                ME.pt(Prop::Flier, 4, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::Cleanup),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, REFLEXES, 1),
            ]),
        Scenario::new("Lightning Reflexes that left and returned is not sacrificed")
            .interaction(&[Card::Flicker])
            .hand(P0, &[Prop::Vanilla, REFLEXES, Card::Flicker])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(P0, &[Permanent::new(Prop::Flier)])
            .actions(&[
                ME.casts(Prop::Vanilla),
                FLASHED,
                Resolve,
                Resolve,
                ME.casts(Card::Flicker),
                ME.targets(REFLEXES),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Prop::Flier),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(REFLEXES, 1),
                ME.pt(Prop::Flier, 4, 1),
            ]),
        Scenario::new("Whoever controls Lightning Reflexes by the cleanup step sacrifices it")
            .interaction(&[Card::AuraGraft])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[REFLEXES])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Prop::Vanilla])
            .hand(P1, &[Card::AuraGraft])
            .battlefield(P1, &[Card::Island, Card::Island, Prop::Flier])
            .actions(&[
                FLASHED,
                ME.targets(Prop::Vanilla),
                THEM.casts(Card::AuraGraft),
                THEM.controls(REFLEXES, 1),
                THEM.pt(Prop::Flier, 4, 1),
                THEM.done_attacking(),
                advance_to(2, TurnStep::Cleanup),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, REFLEXES, 1),
            ]),
        // Ruling: "The sacrifice occurs only if you cast it using its own ability."
        Scenario::new("Lightning Reflexes given flash by another card is not sacrificed")
            .interaction(&[Card::VedalkenOrrery])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[REFLEXES])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::VedalkenOrrery,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.casts(REFLEXES),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(REFLEXES, 1),
            ]),
        // CR 707.10: "a copy of a spell isn't cast", so nobody cast the copy at any time.
        Scenario::new("A copy of Lightning Reflexes on the stack becomes an Aura that stays")
            .interaction(&[Card::LithoformEngine])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[REFLEXES])
            .battlefield(P0, &[Card::Mountain; 6])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::LithoformEngine),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .actions(&[
                FLASHED,
                ME.activates(Card::LithoformEngine, 2),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::End),
                ME.pt(Prop::Vanilla, 4, 1),
                advance_to(2, TurnStep::Cleanup),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, REFLEXES, 1),
                ME.controls(REFLEXES, 1),
                ME.pt(Prop::Vanilla, 3, 1),
            ]),
        Scenario::new("The next player's cleanup step takes Lightning Reflexes with three seated")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[REFLEXES])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P2, &[Prop::Vanilla])
            .actions(&[
                FLASHED,
                advance_to(2, TurnStep::Cleanup),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, REFLEXES, 1),
            ]),
    ];
}
