// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathedral Membrane {1}{W/P}
//! Artifact Creature — Phyrexian Wall, 0/3
//!
//! ({W/P} can be paid with either {W} or 2 life.)
//! Defender
//! When this creature dies during combat, it deals 6 damage to each creature it blocked this
//! combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CathedralMembrane
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .triggers_while(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        })
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::BlockedEarlierBy(&Objects::This)),
            amount: Amount::Fixed(6),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEMBRANE: &str = Card::CathedralMembrane;
    const WURM: &str = "Scaled Wurm";

    pub const SCENARIOS: &[Scenario] = &[
        // The Membrane has no power, so only its ability can kill the 7/6 it blocked.
        Scenario::new(
            "Cathedral Membrane dies blocking and deals 6 damage to the blocked creature",
        )
        .battlefield(P0, &[WURM])
        .battlefield(P1, &[MEMBRANE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WURM),
            Action::choose(P1, DecisionKind::Blocker, MEMBRANE),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, MEMBRANE, 1),
            ME.has(Zone::Graveyard, WURM, 1),
        ]),
    ];
}
