// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Spores {G}
//! Creature — Human Shaman, 1/1
//!
//! {1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X
//! until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrOfSpores
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::reveal_x(Filter::Colors(Colors::GREEN)),
            CostPart::SACRIFICE,
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPORES: &str = Card::MartyrOfSpores;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Martyr of Spores gives +2/+2 for two green cards until end of turn")
                .battlefield(P0, &[SPORES, BEAR, Card::Forest])
                .hand(P0, &[SPORES, Prop::GreenWhiteCreature])
                .library(P0, &[Card::Forest])
                .library(P1, &[Card::Forest])
                .actions(&[
                    ME.activates(SPORES, 0),
                    ME.x(2),
                    ME.targets(BEAR),
                    ME.picks(SPORES),
                    Resolve,
                    ME.pt(BEAR, 4, 4),
                    ME.has_cards(Zone::Hand, 2),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    ME.pt(BEAR, 2, 2),
                ]),
        ];
}
