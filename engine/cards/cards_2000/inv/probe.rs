// Generated from the card store by `just card header`: notes go below the end marker.
//! Probe {2}{U}
//! Sorcery
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! Draw three cards, then discard two cards. If this spell was kicked, target player discards two
//! cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Probe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player().if_paid(CastingKind::Kicker))
        .effect(&sequence(&[
            draw(you(), 3),
            discard(you(), 2),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &discard(target_player(), 2),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROBE: &str = Card::Probe;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: PROBE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    /// Probe in hand with the mana to kick it, three cards to draw and a hand for each player.
    const fn probing(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[PROBE, Prop::Vanilla, Prop::Vanilla])
            .hand(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
    }

    pub const SCENARIOS: &[Scenario] = &[
        probing("Probe cast without kicker has no target").actions(&[
            ME.casts(PROBE),
            Resolve,
            ME.picks(Prop::Vanilla),
            ME.picks(Prop::Vanilla),
            ME.has(Zone::Hand, Card::Plains, 3),
            THEM.has(Zone::Hand, Card::Forest, 3),
        ]),
        probing("Probe cast with kicker makes the target player discard two cards").actions(&[
            KICKED,
            ME.targets_player(THEM),
            Resolve,
            ME.picks(Prop::Vanilla),
            ME.picks(Prop::Vanilla),
            ME.has(Zone::Hand, Card::Plains, 3),
            THEM.has(Zone::Hand, Card::Forest, 1),
        ]),
    ];
}
