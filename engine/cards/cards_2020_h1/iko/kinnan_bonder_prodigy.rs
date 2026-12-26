// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinnan, Bonder Prodigy {G}{U}
//! Legendary Creature — Human Druid, 2/2
//!
//! Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced.
//! {5}{G}{U}: Look at the top five cards of your library. You may put a non-Human creature card
//! from among them onto the battlefield. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXTRA_MANA: ManaChange = ManaChange::adds(Tapped::Your(nonland()), Added::TypeProduced);

pub static CARD: CardDef = Printed::KinnanBonderProdigy
    .abilities(&[
        Ability::mana_change(&EXTRA_MANA),
        Ability::activated(Cost::mana(mana("{5}{G}{U}"))).effect(&dig_choose(
            you(),
            5,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                ]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Tapping Llanowar Elves adds an extra green mana, and Sol Ring adds an extra colorless mana",
        )
        .interaction(&[Card::LlanowarElves, Card::SolRing])
        .battlefield(
            P0,
            &[
                Card::KinnanBonderProdigy,
                Card::LlanowarElves,
                Card::SolRing,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::GrizzlyBears, Card::HillGiant])
        .actions(&[
            ME.casts(Card::GrizzlyBears),
            Resolve,
            ME.controls(Card::GrizzlyBears, 1),
            ME.casts(Card::HillGiant),
            Resolve,
            ME.controls(Card::HillGiant, 1),
        ]),
    ];
}
