// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromantic Summons {4}{B}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, that
//! creature enters with two additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::NecromanticSummons
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONS: &str = Card::NecromanticSummons;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "with spell mastery an opponent's creature enters under your control with two counters",
        )
        .battlefield(P0, &[Card::Swamp; 5])
        .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
        .hand(P0, &[SUMMONS])
        .graveyard(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(SUMMONS),
            Resolve,
            ME.controls(Prop::Vanilla, 1),
            ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
        ]),
        Scenario::new("with one instant in the graveyard the creature enters with no counters")
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P0, &[Prop::Instant])
            .hand(P0, &[SUMMONS])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SUMMONS),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
    ];
}
