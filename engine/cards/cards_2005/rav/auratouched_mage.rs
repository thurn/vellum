// Generated from the card store by `just card header`: notes go below the end marker.
//! Auratouched Mage {5}{W}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, search your library for an Aura card that could enchant it. If this
//! creature is still on the battlefield, put that Aura card onto the battlefield attached to it.
//! Otherwise, reveal the Aura card and put it into your hand. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURA: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    could_enchant(&Objects::This),
]);

pub static CARD: CardDef = Printed::AuratouchedMage
    .abilities(&[when_enters(&sequence(&[
        search(you(), AURA, Found::KeepWithoutShuffle),
        if_else(
            Condition::OnBattlefield(this()),
            &put_onto_attached(&onto_battlefield(those()), &Filter::OneOf(&Objects::This)),
            &sequence(&[reveal(those()), return_to_hand(those())]),
        ),
        shuffle(you()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGE: &str = Card::AuratouchedMage;

    // The Mage is asked as it last existed, a creature that Pacifism could enchant.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Auratouched Mage finds an Aura for your hand once it has left")
            .interaction(&[Card::Pacifism, Card::SwordsToPlowshares])
            .hand(P0, &[MAGE, Card::SwordsToPlowshares])
            .battlefield(P0, &[Card::Plains; 7])
            .library(P0, &[Card::Pacifism, Card::Island])
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.casts(Card::SwordsToPlowshares),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Pacifism),
                ME.has(Zone::Hand, Card::Pacifism, 1),
                ME.has(Zone::Exile, MAGE, 1),
            ]),
        // Protection from multicolored is not in `Derived::protection`, so `could_have_enchanted`
        // reads it from the departed host's copiable face (`Soldier of the Pantheon`).
        Scenario::new(
            "Auratouched Mage that copied Soldier of the Pantheon skips a multicolored Aura",
        )
        .interaction(&[
            Card::Cytoshape,
            Card::SoldierOfThePantheon,
            Card::MagefireWings,
            Card::FatedRetribution,
        ])
        .hand(P0, &[MAGE, Card::Cytoshape, Card::FatedRetribution])
        .battlefield(
            P0,
            &[
                Card::SoldierOfThePantheon,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Forest,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P0, &[Card::MagefireWings, Card::Island])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            ME.casts(Card::Cytoshape),
            Resolve,
            ME.picks(Card::SoldierOfThePantheon),
            ME.controls(Card::SoldierOfThePantheon, 2),
            ME.casts(Card::FatedRetribution),
            Resolve,
            Resolve,
            ME.has(Zone::Library, Card::MagefireWings, 1),
            ME.has(Zone::Hand, Card::MagefireWings, 0),
            ME.has(Zone::Graveyard, MAGE, 1),
        ]),
    ];
}
