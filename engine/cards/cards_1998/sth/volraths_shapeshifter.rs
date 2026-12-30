// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Shapeshifter {1}{U}{U}
//! Creature — Phyrexian Shapeshifter, 0/1
//!
//! As long as the top card of your graveyard is a creature card, this creature has the full text of
//! that card and has the text "{2}: Discard a card." (This creature has that card's name, mana
//! cost, color, types, abilities, power, and toughness.)
//! {2}: Discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCARD: Ability = Ability::activated(Cost::mana(mana("{2}"))).effect(&discard(you(), 1));

pub static CARD: CardDef = Printed::VolrathsShapeshifter
    // What the text it takes has besides what is printed on the card.
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[DISCARD])
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::FullTextOfGraveyardTop {
                card: &Filter::Types(Types::CREATURE),
                with: ExceptIx::new(0),
            }],
        }),
        DISCARD,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAPESHIFTER: &str = Card::VolrathsShapeshifter;
    const CREATURE: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it is the creature card on top of the graveyard until another card is")
            .at(3, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(SHAPESHIFTER)])
            .battlefield(P0, &[ISLAND; 4])
            .graveyard(P0, &[FLIER, CREATURE])
            .hand(P0, &[ISLAND; 2])
            .hand(P1, &[ISLAND])
            .actions(&[
                ME.controls(FLIER, 1),
                ME.controls(SHAPESHIFTER, 0),
                ME.pt(FLIER, 3, 1),
                ME.has_subtype(FLIER, Subtype::Spirit, true),
                ME.has_subtype(FLIER, Subtype::Shapeshifter, false),
                ME.colored(Zone::Battlefield, FLIER, Colors::WHITE),
                // The ability that the text comes with.
                ME.activates_granted(FLIER, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
                ME.controls(FLIER, 0),
                ME.controls(SHAPESHIFTER, 1),
                ME.pt(SHAPESHIFTER, 0, 1),
                ME.colored(Zone::Battlefield, SHAPESHIFTER, Colors::BLUE),
            ]),
        Scenario::new("only the very top card counts, and its own ability changes it")
            .at(3, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(SHAPESHIFTER)])
            .battlefield(P0, &[ISLAND; 4])
            .graveyard(P0, &[ISLAND, FLIER])
            .graveyard(P1, &[FLIER])
            .hand(P0, &[CREATURE])
            .actions(&[
                ME.controls(SHAPESHIFTER, 1),
                ME.pt(SHAPESHIFTER, 0, 1),
                ME.activates(SHAPESHIFTER, 1),
                Resolve,
                ME.controls(CREATURE, 1),
                ME.pt(CREATURE, 2, 1),
            ]),
        Scenario::new("its counters stay as its text changes")
            .at(3, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[Permanent::new(SHAPESHIFTER).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P0, &[ISLAND; 2])
            .hand(P0, &[CREATURE])
            .actions(&[
                ME.pt(SHAPESHIFTER, 2, 3),
                ME.activates(SHAPESHIFTER, 1),
                Resolve,
                ME.pt(CREATURE, 4, 3),
                ME.counters(CREATURE, CounterKind::PlusOne, 2),
            ]),
    ];
}
