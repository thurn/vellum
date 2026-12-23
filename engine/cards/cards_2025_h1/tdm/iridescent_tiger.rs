// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Tiger {4}{R}
//! Creature — Cat, 3/4
//!
//! When this creature enters, if you cast it, add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridescentTiger
    .abilities(&[when_enters(&sequence(&[
        add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
    ]))
    .only_if(&Condition::Cast(Objects::This))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TIGER: &str = Card::IridescentTiger;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A cast Iridescent Tiger adds one mana of each color")
                .hand(P0, &[TIGER])
                .battlefield(P0, &[Card::Mountain; 5])
                .actions(&[
                    ME.casts(TIGER),
                    Resolve,
                    Resolve,
                    ME.mana(ManaColor::White, 1),
                    ME.mana(ManaColor::Blue, 1),
                    ME.mana(ManaColor::Black, 1),
                    ME.mana(ManaColor::Red, 1),
                    ME.mana(ManaColor::Green, 1),
                ]),
        ];
}
