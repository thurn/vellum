// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Favor {2}{G}
//! Enchantment
//!
//! {3}{G}: Target opponent reveals a card at random from their hand. Target creature gets +X/+X
//! until end of turn, where X is the revealed card's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Amount = Amount::ManaValue(Objects::Those);

pub static CARD: CardDef = Printed::PlaneswalkersFavor
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .targeting(&[TargetSpec::opponent(), TargetSpec::creature()])
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            modify(
                nth_target(1),
                &[Modification::plus_pt_by(&REVEALED, &REVEALED)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("the revealed card's mana value is added")
        .battlefield(
            P0,
            &[
                Card::PlaneswalkersFavor,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::GrizzlyBears,
            ],
        )
        .hand(P1, &[Card::HillGiant])
        .actions(&[
            ME.activates(Card::PlaneswalkersFavor, 0),
            Resolve,
            ME.pt(Card::GrizzlyBears, 6, 6),
        ])];
}
