// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Witch {2}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Add {B}{B}{B}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogWitch
    .abilities(&[Ability::mana(
        Cost::of(
            mana("{B}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ),
        ManaSet::of(ManaColor::Black, 3),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WITCH: &str = Card::BogWitch;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("discarding a card turns one black mana into three")
                .battlefield(P0, &[WITCH, Card::Swamp])
                .hand(P0, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(WITCH, 0),
                    ME.mana(ManaColor::Black, 3),
                    ME.has_cards(Zone::Hand, 0),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
