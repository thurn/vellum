// Generated from the card store by `just card header`: notes go below the end marker.
//! Janice Rand, Essential Aide {3}{G}
//! Legendary Creature — Human Advisor, 3/3
//!
//! Whenever a commander you control enters or attacks, put a +1/+1 counter on it, then reveal cards
//! from the top of your library until you reveal a land card. Put that card onto the battlefield
//! tapped and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A commander you control"
const COMMANDER_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Whose(&Players::You), Filter::Commander]);
const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(COMMANDER_YOU_CONTROL),
);
const ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(COMMANDER_YOU_CONTROL),
);
static COUNTER_AND_LAND: Effect = sequence(&[
    add_counters(that_card(), CounterKind::PlusOne, 1),
    reveal_until_then(
        you(),
        Filter::Types(Types::LAND),
        &Revealed::new(
            PutTo::Battlefield { tapped: true },
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
    ),
]);
pub static CARD: CardDef = Printed::JaniceRandEssentialAide
    .abilities(&[
        Ability::triggered(&ENTERS).effect(&COUNTER_AND_LAND),
        Ability::triggered(&ATTACKS)
            .effect(&COUNTER_AND_LAND)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Janice Rand as a commander gets a counter and puts the first land in tapped")
        .format(GameFormat::Commander)
        .hand(P0, &[Card::JaniceRandEssentialAide])
        .commander(P0, Card::JaniceRandEssentialAide)
        .command_zone(P1, &[Card::JaniceRandEssentialAide])
        .battlefield(P0, &[Card::Forest; 4])
        .library(P0, &[Prop::Vanilla, Card::Island, Card::Mountain])
        .actions(&[
            ME.casts(Card::JaniceRandEssentialAide),
            Resolve,
            Resolve,
            ME.counters(Card::JaniceRandEssentialAide, CounterKind::PlusOne, 1),
            ME.tapped(Card::Island, 1),
            ME.has(Zone::Library, Prop::Vanilla, 1),
        ])];
}
