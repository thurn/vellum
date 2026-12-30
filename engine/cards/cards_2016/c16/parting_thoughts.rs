// Generated from the card store by `just card header`: notes go below the end marker.
//! Parting Thoughts {2}{B}
//! Sorcery
//!
//! Destroy target creature. You draw X cards and you lose X life, where X is the number of counters
//! on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PartingThoughts
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            Effect::Draw {
                player: you(),
                count: Amount::AllCounters(&nth_target(0)),
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::AllCounters(&nth_target(0)),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1, 2])
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THOUGHTS: &str = Card::PartingThoughts;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("counters of any kind are counted as the creature last had them")
                .hand(P0, &[THOUGHTS])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .permanents(
                    P1,
                    &[Permanent::new(Prop::GreenCreature).counters(CounterKind::Charge, 2)],
                )
                .actions(&[
                    ME.casts(THOUGHTS),
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                    ME.life(18),
                ]),
        ];
}
