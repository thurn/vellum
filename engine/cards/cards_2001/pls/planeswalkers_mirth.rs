// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Mirth {2}{W}
//! Enchantment
//!
//! {3}{W}: Target opponent reveals a card at random from their hand. You gain life equal to that
//! card's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaneswalkersMirth
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Planeswalker's Mirth gains life equal to the revealed card's mana value",
            )
            .battlefield(
                P0,
                &[
                    Card::PlaneswalkersMirth,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(Card::PlaneswalkersMirth, 0),
                Resolve,
                THEM.has(Zone::Hand, Prop::GreenCreature, 1),
                ME.life(22),
            ]),
        ];
}
