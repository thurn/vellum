// Generated from the card store by `just card header`: notes go below the end marker.
//! Scatter to the Winds {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Awaken 3—{4}{U}{U} (If you cast this spell for {4}{U}{U}, also put three +1/+1 counters on
//! target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScatterToTheWinds
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{U}{U}"),
        counters: 3,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::ScatterToTheWinds;

    /// P0 casts the spell for its awaken cost.
    const AWAKENS: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scatter to the Winds counters a spell and awakens a land")
                .hand(P0, &[SPELL, Prop::Artifact])
                .battlefield(P0, &[Card::Island; 7])
                .permanents(
                    P0,
                    &[Permanent::new(Card::Plains), Permanent::new(Card::Plains)],
                )
                .actions(&[
                    ME.casts(Prop::Artifact),
                    AWAKENS,
                    ME.targets(Card::Plains),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Artifact, 1),
                    ME.pt(Card::Plains, 3, 3),
                ]),
        ];
}
