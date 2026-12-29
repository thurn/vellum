// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud's Limit Break {1}{W}
//! Instant
//!
//! Tiered (Choose one additional cost.)
//! • Cross-Slash — {0} — Destroy target tapped creature.
//! • Blade Beam — {1} — Destroy any number of target tapped creatures with different controllers.
//! • Omnislash — {3}{W} — Destroy all tapped creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAPPED_CREATURE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]);

pub static CARD: CardDef = Printed::CloudsLimitBreak
    .abilities(&[Ability::modal(&Modal::tiered(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(TAPPED_CREATURE)],
        )
        .costed(ManaCost::NONE, Some("Cross-Slash")),
        Mode::new(
            &destroy(target()),
            &[
                TargetSpec::up_to(u8::MAX, TargetKind::Permanent, TAPPED_CREATURE)
                    .different(Quality::Controller),
            ],
        )
        .costed(mana("{1}"), Some("Blade Beam")),
        Mode::new(&destroy(permanents(TAPPED_CREATURE)), &[])
            .costed(mana("{3}{W}"), Some("Omnislash")),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::CloudsLimitBreak;

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blade Beam destroys one tapped creature per controller in three seats")
            .seats(3)
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[SPELL])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Prop::GreenCreature).tapped(),
                ],
            )
            .permanents(P2, &[Permanent::new(Prop::GreenWhiteCreature).tapped()])
            .actions(&[
                ME.casts(SPELL),
                mode(1),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                Player(P1).controls(Prop::Vanilla, 0),
                Player(P1).controls(Prop::GreenCreature, 1),
                Player(P2).controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("Omnislash destroys all tapped creatures and leaves untapped ones")
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P0, &[SPELL])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Prop::GreenCreature),
                ],
            )
            .actions(&[
                ME.casts(SPELL),
                mode(2),
                Resolve,
                Player(P1).controls(Prop::Vanilla, 0),
                Player(P1).controls(Prop::GreenCreature, 1),
            ]),
    ];
}
