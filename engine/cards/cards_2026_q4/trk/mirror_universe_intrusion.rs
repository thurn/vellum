// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Universe Intrusion {1}{U}{B}
//! Sorcery
//!
//! Kicker {4}{U}{B} (You may pay an additional {4}{U}{B} as you cast this spell.)
//! Create a token that's a copy of target creature an opponent controls, except it has menace. If
//! this spell was kicked, instead for each creature target opponent controls, create a token that's
//! a copy of that creature, except it has menace.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::MirrorUniverseIntrusion
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::MENACE)])])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(THEIR_CREATURE).unless_paid(CastingKind::Kicker),
            TargetSpec::opponent().if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &create_copy_except(
                you(),
                permanents_controlled_by(&nth_target_player(1), creature()),
                ExceptIx::new(0),
            ),
            &create_copy_except(you(), target(), ExceptIx::new(0)),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}{U}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kicked, it copies each creature of the one opponent it targets")
                .seats(3)
                .hand(P0, &[Card::MirrorUniverseIntrusion])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
                .battlefield(P2, &[Prop::Artifact, Prop::ColorlessCreature])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::MirrorUniverseIntrusion,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.targets_player(THEM),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    ME.controls(Prop::Flier, 1),
                    ME.controls(Prop::ColorlessCreature, 0),
                ]),
        ];
}
