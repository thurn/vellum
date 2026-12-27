// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Reclamation {3}{G}
//! Instant
//!
//! Mill four cards, then return a creature card and a land card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenReclamation
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 4),
        choose_most_of_each(
            you(),
            Objects::Matching(
                &cards_in(Zone::Graveyard, &you(), Filter::Any),
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            ),
            Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SuddenReclamation;

    pub const SCENARIOS: &[Scenario] = &[
        // Dryad Arbor is a creature card and a land card, but fills only one of the two.
        Scenario::new("A land creature alone in the graveyard is returned once")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Forest; 4])
            .graveyard(P0, &[Card::DryadArbor])
            .library(P0, &[Prop::Instant; 5])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.has(Zone::Hand, Card::DryadArbor, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 4),
            ]),
        // Taking the land creature first must not leave the other role empty.
        Scenario::new("A land creature takes the role that no other card can fill")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Forest; 4])
            .graveyard(P0, &[Card::DryadArbor, Prop::Vanilla])
            .library(P0, &[Prop::Instant; 5])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Hand, Card::DryadArbor, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        // With two creature cards and no land card, only one creature card comes back.
        Scenario::new("With no land card, one creature card is returned")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Forest; 4])
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Prop::Instant; 5])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.picks(Prop::Flier),
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
