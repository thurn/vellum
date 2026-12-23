// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tree City
//! Legendary Land
//!
//! As Three Tree City enters, choose a creature type.
//! {T}: Add {C}.
//! {2}, {T}: Choose a color. Add an amount of mana of that color equal to the number of creatures
//! you control of the chosen type.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeTreeCity
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &[Term::counted_of_one_color(Amount::Count(&permanents(
                Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            )))],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CITY: &str = Card::ThreeTreeCity;
    const ELF: &str = Card::ElvishWarrior;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Three Tree City counts only your creatures of the chosen type")
                .interaction(&[ELF, Card::MotherOfRunes])
                .hand(P0, &[CITY])
                .battlefield(
                    P0,
                    &[Card::Forest, Card::Island, ELF, ELF, Card::MotherOfRunes],
                )
                .battlefield(P1, &[ELF])
                .library(P0, &[Card::Forest])
                .library(P1, &[Card::Forest])
                .actions(&[
                    ME.plays(CITY),
                    ME.chooses_named("Elf"),
                    ME.activates(Card::Forest, 0),
                    ME.activates(Card::Island, 0),
                    ME.activates(CITY, 2),
                    ME.chooses_color(Colors::RED),
                    // Two Elves of your own: not the Human, not the opponent's Elf.
                    ME.mana(ManaColor::Red, 2),
                ]),
        ];
}
