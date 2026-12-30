// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Reincarnation {G}
//! Instant
//!
//! Cast this spell only after combat.
//! Destroy all creatures that were blocked by target Wall this turn. They can't be regenerated. For
//! each creature that died this way, put a creature card from the graveyard of the player who
//! controlled that creature the last time it became blocked by that Wall onto the battlefield under
//! its owner's control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphOfReincarnation
    .cast_only_if(&Condition::Any(&[
        during(None, TurnPoint::Step(TurnStep::PostcombatMain)),
        during(None, TurnPoint::Phase(TurnPhase::Ending)),
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Wall)))
        .effect(&sequence(&[
            destroy_without_regeneration(Objects::BlockedThisTurnBy(&target())),
            for_each_object(
                matching(&those(), Filter::InZone(Zone::Graveyard)),
                &choose(
                    you(),
                    Objects::ExceptThose(&Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::ControllerWhenBlockedBy {
                            attacker: &Objects::Each,
                            blocker: &target(),
                        },
                        filter: creature(),
                    }),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLYPH: &str = Card::GlyphOfReincarnation;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "A creature the Wall blocked makes way for another from its controller's graveyard",
        )
        .interaction(&[Card::WallOfStone, Card::CrawWurm])
        .battlefield(P0, &[Prop::GreenCreature, Prop::Vanilla, Card::Forest])
        .battlefield(P1, &[Card::WallOfStone])
        .hand(P0, &[GLYPH])
        .graveyard(P0, &[Card::CrawWurm])
        .actions(&[
            ME.attacks_with(Prop::GreenCreature),
            ME.attacks_with(Prop::Vanilla),
            THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
            THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(GLYPH),
            Resolve,
            ME.picks(Card::CrawWurm),
            ME.controls(Card::CrawWurm, 1),
            ME.controls(Prop::Vanilla, 1),
            ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            THEM.controls(Card::WallOfStone, 1),
        ]),
        Scenario::new("The creature just destroyed may be the one put onto the battlefield")
            .interaction(&[Card::WallOfStone])
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::WallOfStone, Card::Forest])
            .hand(P1, &[GLYPH])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                THEM.casts(GLYPH),
                ME.controls(Prop::GreenCreature, 1),
                ME.tapped(Prop::GreenCreature, 0),
            ]),
        Scenario::new("Two creatures are chosen before either enters, and neither twice")
            .interaction(&[Card::WallOfGlare])
            .battlefield(P0, &[Prop::GreenCreature, Prop::Vanilla, Card::Forest])
            .battlefield(P1, &[Card::WallOfGlare])
            .hand(P0, &[GLYPH])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfGlare),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfGlare),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(GLYPH),
                Resolve,
                ME.picks(Prop::GreenCreature),
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
