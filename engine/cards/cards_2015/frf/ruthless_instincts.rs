// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Instincts {2}{G}
//! Instant
//!
//! Choose one —
//! • Target nonattacking creature gains reach and deathtouch until end of turn. Untap it.
//! • Target attacking creature gets +2/+2 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessInstincts
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::REACH.union(Keywords::DEATHTOUCH),
                    )],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ]),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Attacking),
                ]),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // A blocker is a nonattacking creature: deathtouch lets it destroy a larger attacker.
        Scenario::new("A nonattacking blocker gains deathtouch")
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 4)],
            )
            .hand(P1, &[Card::RuthlessInstincts])
            .battlefield(
                P1,
                &[
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                THEM.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.casts(Card::RuthlessInstincts),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
