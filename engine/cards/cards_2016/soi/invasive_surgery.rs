// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasive Surgery {U}
//! Instant
//!
//! Counter target sorcery spell.
//! Delirium — If there are four or more card types among cards in your graveyard, search the
//! graveyard, hand, and library of that spell's controller for any number of cards with the same
//! name as that spell, exile those cards, then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::InvasiveSurgery
    .flavor_words(&[FlavorWord::last(0, "Delirium")])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::SORCERY),
        ))
        .effect(&sequence(&[
            counter(target()),
            if_then(
                DELIRIUM,
                &search_zones(
                    you(),
                    &Players::ControllerOf(target()),
                    &[Zone::Graveyard, Zone::Hand, Zone::Library],
                    Filter::SameNameAs(&target()),
                    Found::Exile,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SURGERY: &str = Card::InvasiveSurgery;
    const VERDICT: &str = Card::SupremeVerdict;
    const SPELL: &str = Prop::UntargetedSpell;
    /// Four card types: artifact, creature, instant and land.
    const FOUR_TYPES: &[&str] = &[Prop::Artifact, Prop::Vanilla, Prop::Instant, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // The countered card itself is counted among the cards found.
        Scenario::new("Invasive Surgery exiles the countered sorcery's name from three zones")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[SURGERY])
            .graveyard(P0, FOUR_TYPES)
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[SPELL, SPELL])
            .graveyard(P1, &[SPELL])
            .library(P1, &[SPELL, Card::Swamp])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(SPELL),
                ME.casts(SURGERY),
                Resolve,
                ME.picks_up_to(SPELL),
                ME.picks_up_to(SPELL),
                ME.picks_up_to(SPELL),
                ME.picks_up_to(SPELL),
                THEM.has(Zone::Exile, SPELL, 4),
                THEM.has_cards(Zone::Library, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        // A spell that can't be countered stays on the stack, and its name is still searched
        // for (see CR 101.2). The searcher may find none (see CR 701.23b).
        Scenario::new("Invasive Surgery searches for a sorcery it can't counter")
            .interaction(&[VERDICT])
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[SURGERY])
            .graveyard(P0, FOUR_TYPES)
            .battlefield(
                P1,
                &[Card::Plains, Card::Plains, Card::Island, Card::Island],
            )
            .hand(P1, &[VERDICT, VERDICT])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(VERDICT),
                ME.casts(SURGERY),
                Resolve,
                ME.done_picking(),
                THEM.has(Zone::Graveyard, VERDICT, 1),
                THEM.has(Zone::Hand, VERDICT, 1),
                THEM.has_cards(Zone::Exile, 0),
            ]),
        // Three card types are not enough, so the spell is only countered.
        Scenario::new("Invasive Surgery only counters without delirium")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[SURGERY])
            .graveyard(P0, &[Prop::Artifact, Prop::Vanilla, Prop::Instant])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[SPELL, SPELL])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(SPELL),
                ME.casts(SURGERY),
                THEM.has(Zone::Graveyard, SPELL, 1),
                THEM.has(Zone::Hand, SPELL, 1),
            ]),
    ];
}
