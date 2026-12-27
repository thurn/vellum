// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbiter of the Ideal {4}{U}{U}
//! Creature — Sphinx, 4/5
//!
//! Flying
//! Inspired — Whenever this creature becomes untapped, reveal the top card of your library. If it's
//! an artifact, creature, or land card, you may put it onto the battlefield with a manifestation
//! counter on it. That permanent is an enchantment in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ArbiterOfTheIdeal
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            if_then(
                Condition::Is(
                    those(),
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
                ),
                &may(
                    you(),
                    &put_onto_battlefield(&PutOnto {
                        counters: &[(CounterKind::Manifestation, Amount::Fixed(1))],
                        // The type is there as the permanent enters, so what triggers on an
                        // enchantment entering sees it, and it stays without the counter.
                        changed: &[Modification::AddTypes(Types::ENCHANTMENT)],
                        ..onto_battlefield(those())
                    }),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARBITER: &str = Card::ArbiterOfTheIdeal;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Arbiter's land enters as an enchantment with a manifestation counter")
            .interaction(&[Card::DoomwakeGiant])
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(ARBITER).tapped()])
            .battlefield(P0, &[Card::DoomwakeGiant])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains, Prop::Instant, Card::Plains])
            .library(P1, &[Prop::Instant, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(Card::Plains, 1),
                ME.counters(Card::Plains, CounterKind::Manifestation, 1),
                // The land's entry is an enchantment entering, for constellation.
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("Arbiter leaves an instant on top of the library")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(ARBITER).tapped()])
            .library(P0, &[Prop::Instant, Prop::Vanilla, Card::Plains])
            .library(P1, &[Prop::Vanilla, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Library, 3),
                ME.library_top(&[Prop::Instant]),
                ME.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Arbiter's controller may leave the revealed creature card on top")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(ARBITER).tapped()])
            .library(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.controls(Prop::Vanilla, 0),
                // Still on top, it is the card drawn in the draw step that follows.
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Arbiter does not trigger when another creature untaps")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[ARBITER])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                stack(0),
                ME.has_cards(Zone::Library, 3),
            ]),
    ];
}
