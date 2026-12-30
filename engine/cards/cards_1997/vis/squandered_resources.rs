// Generated from the card store by `just card header`: notes go below the end marker.
//! Squandered Resources {B}{G}
//! Enchantment
//!
//! Sacrifice a land: Add one mana of any type the sacrificed land could produce.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: [Term; 1] = [Term::paid_could_produce()];

pub static CARD: CardDef = Printed::SquanderedResources
    .abilities(&[Ability::mana_of(
        Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
        &TERMS,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SQUANDERED: &str = Card::SquanderedResources;

    pub const SCENARIOS: &[Scenario] = &[
        // Scrubland could produce two types, so its controller chooses. A Forest could produce
        // only one, so there is nothing to ask.
        Scenario::new("Squandered Resources asks which type only of a land that makes several")
            .interaction(&[Card::Scrubland])
            .battlefield(P0, &[SQUANDERED, Card::Forest])
            .permanents(P0, &[Permanent::new(Card::Scrubland).tapped()])
            .actions(&[
                ME.activates(SQUANDERED, 0),
                ME.picks(Card::Scrubland),
                ME.chooses_color(Colors::BLACK),
                ME.mana(ManaColor::Black, 1),
                ME.mana(ManaColor::White, 0),
                ME.has(Zone::Graveyard, Card::Scrubland, 1),
                ME.activates(SQUANDERED, 0),
                ME.mana(ManaColor::Green, 1),
                ME.has(Zone::Graveyard, Card::Forest, 1),
            ]),
        Scenario::new("Squandered Resources gets no mana from a land that makes none")
            .interaction(&[Card::MazeOfIth])
            .battlefield(P0, &[SQUANDERED, Card::MazeOfIth, Card::Forest])
            .actions(&[
                ME.activates(SQUANDERED, 0),
                ME.picks(Card::MazeOfIth),
                ME.has(Zone::Graveyard, Card::MazeOfIth, 1),
                ME.mana(ManaColor::Colorless, 0),
                ME.mana(ManaColor::Green, 0),
                ME.controls(Card::Forest, 1),
            ]),
        // The Forest and its sacrifice make the two mana together, but only by hand: an
        // automatic payment never sacrifices a land, so the spell isn't offered at first.
        Scenario::new("Squandered Resources is activated by hand")
            .battlefield(P0, &[SQUANDERED, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: Prop::GreenCreature,
                    available: false,
                }),
                ME.activates(Card::Forest, 0),
                ME.activates(SQUANDERED, 0),
                ME.mana(ManaColor::Green, 2),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
