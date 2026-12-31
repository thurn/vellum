// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Scorn {2}{B}
//! Enchantment
//!
//! {3}{B}: Target opponent reveals a card at random from their hand. Target creature gets -X/-X
//! until end of turn, where X is the revealed card's mana value. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Amount = Amount::ManaValue(Objects::Those);

pub static CARD: CardDef = Printed::PlaneswalkersScorn
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}")))
        .targeting(&[TargetSpec::opponent(), TargetSpec::creature()])
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            modify(
                nth_target(1),
                &[Modification::minus_pt_by(&REVEALED, &REVEALED)],
                Duration::EndOfTurn,
            ),
        ]))
        .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the revealed card's mana value is taken away")
                .battlefield(
                    P0,
                    &[
                        Card::PlaneswalkersScorn,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::GrizzlyBears,
                    ],
                )
                .hand(P1, &[Card::HillGiant])
                .actions(&[
                    ME.activates(Card::PlaneswalkersScorn, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ]),
        ];
}
