// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminor Szeras {2}{B}
//! Legendary Artifact Creature — Necron, 3/3
//!
//! Secrets of the Soul — {T}, Sacrifice another creature: Add an amount of {B} equal to the
//! sacrificed creature's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IlluminorSzeras
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ]),
        &[Term::counted(
            ManaColor::Black,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )])
    .flavor_words(&[FlavorWord::new(0, "Secrets of the Soul")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SZERAS: &str = Card::IlluminorSzeras;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Illuminor Szeras adds black mana equal to the sacrificed creature's mana value",
    )
    .battlefield(P0, &[SZERAS, Prop::Vanilla])
    .actions(&[
        ME.activates(SZERAS, 0),
        ME.mana(ManaColor::Black, 2),
        ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ME.tapped(SZERAS, 1),
    ])];
}
