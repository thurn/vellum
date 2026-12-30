// Generated from the card store by `just card header`: notes go below the end marker.
//! Triarch Stalker {3}{B}{B}
//! Artifact Creature — Necron, 4/5
//!
//! Targeting Relay — At the beginning of combat on your turn, choose an opponent.
//! Creatures attacking the last chosen player have menace.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriarchStalker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                Effect::LinkChosen,
            ]),
        ),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::Chosen),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Targeting Relay")])
    .card();
