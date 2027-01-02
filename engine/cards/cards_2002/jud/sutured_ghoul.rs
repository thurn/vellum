// Generated from the card store by `just card header`: notes go below the end marker.
//! Sutured Ghoul {4}{B}{B}{B}
//! Creature — Zombie, */*
//!
//! Trample
//! As this creature enters, exile any number of creature cards from your graveyard.
//! Sutured Ghoul's power is equal to the total power of the exiled cards and its toughness is equal
//! to their total toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The exiled cards": those exiled as this creature entered.
const EXILED: Objects = Objects::ExiledWithThis;

pub static CARD: CardDef = Printed::SuturedGhoul
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::exile_any_from_your_graveyard_as_enters(
            &Filter::Types(Types::CREATURE),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&Amount::Power(EXILED), &Amount::Toughness(EXILED))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOUL: &str = Card::SuturedGhoul;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sutured Ghoul totals the creature cards it exiled")
            .battlefield(P0, &[Card::Swamp; 7])
            .hand(P0, &[GHOUL])
            .graveyard(P0, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[
                ME.casts(GHOUL),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.picks_up_to(Card::HillGiant),
                ME.pt(GHOUL, 5, 5),
                ME.has(Zone::Exile, Card::HillGiant, 1),
            ]),
        Scenario::new("Sutured Ghoul that exiles nothing dies")
            .battlefield(P0, &[Card::Swamp; 7])
            .hand(P0, &[GHOUL])
            .graveyard(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(GHOUL),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, GHOUL, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            ]),
        // Its power is 0, so it is in the graveyard before the first player acts.
        Scenario::new("Sutured Ghoul that starts in play took no card from the graveyard")
            .battlefield(P0, &[GHOUL])
            .hand(P0, &[Card::Swamp])
            .graveyard(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.plays(Card::Swamp),
                ME.has(Zone::Graveyard, GHOUL, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            ]),
        // A negative total power stays negative when setting power (see CR 107.1b), which shows
        // once an effect raises it.
        Scenario::new("Sutured Ghoul exiling only Char-Rumbler has power -1")
            .interaction(&[Card::CharRumbler, Card::GiantGrowth])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                ],
            )
            .hand(P0, &[GHOUL, Card::GiantGrowth])
            .graveyard(P0, &[Card::CharRumbler])
            .actions(&[
                ME.casts(GHOUL),
                Resolve,
                ME.picks_up_to(Card::CharRumbler),
                ME.pt(GHOUL, -1, 3),
                ME.casts(Card::GiantGrowth),
                Resolve,
                ME.pt(GHOUL, 2, 6),
            ]),
    ];
}
