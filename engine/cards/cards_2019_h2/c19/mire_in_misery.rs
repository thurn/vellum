// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire in Misery {1}{B}
//! Sorcery
//!
//! Each opponent sacrifices a creature or enchantment of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireInMisery
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::MireInMisery;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mire in Misery lets each opponent choose a creature or an enchantment")
                .seats(3)
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P0, &[CARD_NAME])
                .battlefield(P1, &[Prop::Vanilla, Card::GloriousAnthem])
                .battlefield(P2, &[Prop::Vanilla])
                .interaction(&[Card::GloriousAnthem])
                .actions(&[
                    ME.casts(CARD_NAME),
                    Resolve,
                    THEM.picks(Card::GloriousAnthem),
                    THEM.controls(Card::GloriousAnthem, 0),
                    THEM.controls(Prop::Vanilla, 1),
                    Player(P2).controls(Prop::Vanilla, 0),
                ]),
        ];
}
