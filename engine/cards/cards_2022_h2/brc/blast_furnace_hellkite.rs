// Generated from the card store by `just card header`: notes go below the end marker.
//! Blast-Furnace Hellkite {7}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Artifact offering (You may cast this spell as though it had flash by sacrificing an artifact and
//! paying the difference in mana costs between this and the sacrificed artifact. Mana cost includes
//! color.)
//! Flying, double strike
//! Creatures attacking your opponents have double strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlastFurnaceHellkite
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Types(Types::ARTIFACT),
    )])])
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            Filter::AttackingPlayer(&Players::EachOpponent),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const HELLKITE: &str = Card::BlastFurnaceHellkite;
    /// Artifact offering, the spell's one other way to be cast.
    const OFFERED: Action = Action::Cast {
        player: P0,
        card: HELLKITE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Artifact offering casts it in combat for the artifact's mana cost less")
            .battlefield(P0, &[Card::Mountain; 9])
            .permanents(P0, &[Permanent::new(Prop::Artifact)])
            .hand(P0, &[HELLKITE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                OFFERED,
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                // Its {W} is mana the spell doesn't ask for, so it takes one generic mana off.
                ME.tapped(Card::Mountain, 8),
                Resolve,
                ME.controls(HELLKITE, 1),
            ]),
        // "Blast-Furnace Hellkite's last ability applies to any creature that is attacking one of
        // your opponents, even if another opponent controls that creature."
        Scenario::new("An opponent's creature has double strike as it attacks another opponent")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[HELLKITE])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .library(P1, &[Card::Mountain; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                attacks(THEM, Player(P2)),
                THEM.attacks_with(Prop::GreenCreature),
                attacks(THEM, ME),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                // Twice the Elk's 2, but the Bear's 2 once.
                Player(P2).life(16),
                ME.life(18),
            ]),
        Scenario::new("A creature that attacks an opponent's planeswalker gets no double strike")
            .battlefield(P0, &[HELLKITE, Prop::Vanilla])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has_loyalty(Prop::Planeswalker, 1),
            ]),
    ];
}
