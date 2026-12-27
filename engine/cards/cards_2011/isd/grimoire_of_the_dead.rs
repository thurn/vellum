// Generated from the card store by `just card header`: notes go below the end marker.
//! Grimoire of the Dead {4}
//! Legendary Artifact — Book
//!
//! {1}, {T}, Discard a card: Put a study counter on Grimoire of the Dead.
//! {T}, Remove three study counters from Grimoire of the Dead and sacrifice it: Put all creature
//! cards from all graveyards onto the battlefield under your control. They're black Zombies in
//! addition to their other colors and types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimoireOfTheDead
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&add_counters(this(), CounterKind::Study, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Study, 3),
            CostPart::SACRIFICE,
        ]))
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(
                cards_in(Zone::Graveyard, &Players::EachPlayer, creature()),
                Players::You,
            )),
            modify(
                those(),
                &[
                    Modification::AddColors(Colors::BLACK),
                    Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(Subtype::Zombie)),
                ],
                Duration::Indefinite,
            ),
        ])),
    ])
    .card();
