// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick Draw {R}
//! Instant
//!
//! Target creature you control gets +1/+1 and gains first strike until end of turn. Creatures
//! target opponent controls lose first strike and double strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickDraw
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::opponent(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                permanents_controlled_by(&nth_target_player(1), creature()),
                &[Modification::LoseKeywords(
                    Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAW: &str = Card::QuickDraw;
    /// A 2/1 with first strike.
    const KNIGHT: &str = Card::YouthfulKnight;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Quick Draw gives the attacker first strike and takes the blocker's away",
            )
            .interaction(&[KNIGHT])
            .battlefield(P0, &[Prop::Vanilla, Card::Mountain])
            .battlefield(P1, &[KNIGHT])
            .hand(P0, &[DRAW])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, KNIGHT),
                ME.casts(DRAW),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, KNIGHT, 1),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
            ]),
        ];
}
