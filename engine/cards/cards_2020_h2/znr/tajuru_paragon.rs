// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Paragon {1}{G}
//! Creature — Elf, 3/2
//!
//! Tajuru Paragon is also a Cleric, Rogue, Warrior, and Wizard.
//! Kicker {3}
//! When this creature enters, if it was kicked, reveal the top six cards of your library. You may
//! put a card that shares a creature type with it from among them into your hand. Put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TajuruParagon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Cleric),
                Modification::AddSubtype(Subtype::Rogue),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        })
        .everywhere(),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(6),
            take: Taken::MayTakeRevealed(Filter::SharesCreatureTypeWithObjects(&Objects::This)),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        })
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARAGON: &str = Card::TajuruParagon;

    pub const SCENARIOS: &[Scenario] = &[
        // Stonework Packbeast is a Beast that is also a Cleric wherever it is, so it shares a
        // creature type with the Paragon in the library.
        Scenario::new("kicked Tajuru Paragon takes a card that shares a creature type")
            .interaction(&[Card::StoneworkPackbeast, Card::LlanowarElves])
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[PARAGON])
            .library(
                P0,
                &[
                    Card::StoneworkPackbeast,
                    Card::LlanowarElves,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PARAGON,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(Card::StoneworkPackbeast),
                ME.has(Zone::Hand, Card::StoneworkPackbeast, 1),
                ME.has(Zone::Library, Card::Forest, 4),
            ]),
    ];
}
