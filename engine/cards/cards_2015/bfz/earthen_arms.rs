// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthen Arms {1}{G}
//! Sorcery
//!
//! Put two +1/+1 counters on target permanent.
//! Awaken 4—{6}{G} (If you cast this spell for {6}{G}, also put four +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthenArms
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Any),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{6}{G}"),
        counters: 4,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::EarthenArms;

    /// P0 casts the spell for its awaken cost.
    const AWAKENS: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One land is both targets of Earthen Arms and gets all six counters")
                .hand(P0, &[SPELL])
                .battlefield(P0, &[Card::Forest; 7])
                .actions(&[
                    AWAKENS,
                    ME.targets(Card::Forest),
                    Resolve,
                    ME.counters(Card::Forest, CounterKind::PlusOne, 6),
                    ME.pt(Card::Forest, 6, 6),
                ]),
        ];
}
