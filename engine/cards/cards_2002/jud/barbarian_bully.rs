// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Bully {2}{R}
//! Creature — Human Barbarian, 2/2
//!
//! Discard a card at random: This creature gets +2/+2 until end of turn unless a player has this
//! creature deal 4 damage to them. Activate only once each turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianBully
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard_at_random(1)]))
            .once_each_turn()
            .effect(&first_willing(
                each_player(),
                &deal_damage_to(Players::ThatPlayer, 4),
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The opponent takes 4 damage, so the Bully gets no bonus")
                .battlefield(P0, &[Card::BarbarianBully])
                .hand(P0, &[Card::Island])
                .actions(&[
                    ME.activates(Card::BarbarianBully, 0),
                    Resolve,
                    ME.no(),
                    THEM.yes(),
                    ME.life(20),
                    THEM.life(16),
                ]),
        ];
}
