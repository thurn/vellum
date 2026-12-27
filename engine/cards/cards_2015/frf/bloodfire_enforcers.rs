// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Enforcers {3}{R}
//! Creature — Human Monk, 5/2
//!
//! This creature has first strike and trample as long as an instant card and a sorcery card are in
//! your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireEnforcers
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::All(&[
            exists(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT),
            )),
            exists(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::SORCERY),
            )),
        ])),
        modifications: &[Modification::AddKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENFORCERS: &str = Card::BloodfireEnforcers;
    const BEARS: &str = Card::GrizzlyBears;
    const INSTANT: &str = Prop::Instant;
    const SORCERY: &str = Prop::Sorcery;
    const SPLIT: &str = Card::ResponseResurgence;

    /// The Enforcers attack and are blocked by a 2/2, which kills them unless they strike
    /// first, and whose controller loses life only if they trample.
    const fn blocked(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[ENFORCERS])
            .battlefield(P1, &[BEARS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        blocked("Bloodfire Enforcers has first strike and trample with both card types")
            .graveyard(P0, &[INSTANT, SORCERY])
            .actions(&[
                ME.attacks_with(ENFORCERS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ENFORCERS, 1),
                THEM.controls(BEARS, 0),
                THEM.life(17),
            ]),
        blocked("A split instant and sorcery card gives Bloodfire Enforcers both keywords")
            .interaction(&[SPLIT])
            .graveyard(P0, &[SPLIT])
            .actions(&[
                ME.attacks_with(ENFORCERS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ENFORCERS, 1),
                THEM.life(17),
            ]),
        blocked("An instant card alone gives Bloodfire Enforcers nothing")
            .graveyard(P0, &[INSTANT])
            .graveyard(P1, &[SORCERY])
            .actions(&[
                ME.attacks_with(ENFORCERS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ENFORCERS, 0),
                THEM.life(20),
            ]),
        blocked("A sorcery card alone gives Bloodfire Enforcers nothing")
            .graveyard(P0, &[SORCERY])
            .graveyard(P1, &[INSTANT])
            .actions(&[
                ME.attacks_with(ENFORCERS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(ENFORCERS, 0),
                THEM.life(20),
            ]),
    ];
}
