// Generated from the card store by `just card header`: notes go below the end marker.
//! Ever After {4}{B}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to the battlefield. Each of those
//! creatures is a black Zombie in addition to its other colors and types. Put Ever After on the
//! bottom of its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverAfter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield(target())),
            modify(
                those(),
                &[
                    Modification::AddColors(Colors::BLACK),
                    Modification::AddSubtype(Subtype::Zombie),
                ],
                Duration::Indefinite,
            ),
            put_into_library(this(), LibraryPosition::Bottom),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVER: &str = Card::EverAfter;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ever After returns two creatures as black Zombies and goes to the bottom")
            .hand(P0, &[EVER])
            .graveyard(P0, &[BEARS, GIANT])
            .battlefield(P0, &[Card::Swamp; 6])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(EVER),
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                ME.has_subtype(BEARS, Subtype::Zombie, true),
                ME.has_subtype(BEARS, Subtype::Bear, true),
                ME.has_subtype(GIANT, Subtype::Zombie, true),
                ME.has_subtype(GIANT, Subtype::Giant, true),
                ME.colored(Zone::Battlefield, BEARS, Colors::BLACK.union(Colors::GREEN)),
                ME.colored(Zone::Battlefield, GIANT, Colors::BLACK.union(Colors::RED)),
                ME.library_top(&[Card::Island, EVER]),
            ]),
        Scenario::new("Ever After with no targets still goes to the bottom of the library")
            .hand(P0, &[EVER])
            .battlefield(P0, &[Card::Swamp; 6])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(EVER),
                Resolve,
                ME.has(Zone::Graveyard, EVER, 0),
                ME.library_top(&[Card::Island, EVER]),
            ]),
    ];
}
