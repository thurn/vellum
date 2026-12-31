// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Grub {3}{B}
//! Creature — Insect, 0/5
//!
//! This creature gets +X/+0, where X is the greatest power among creature cards in your graveyard.
//! When this creature enters, mill four cards. (Put the top four cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionGrub
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Greatest(
                    Stat::Power,
                    &cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    ),
                ),
                &Amount::Fixed(0),
            )],
        })
        .where_x(),
        when_enters(&mill(you(), 4)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Carrion Grub takes the greatest power among creature cards in your graveyard",
    )
    .interaction(&[Card::SerraAngel])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::CarrionGrub])
    .graveyard(P0, &[Card::SerraAngel])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::CarrionGrub,
            token: false,
            power: 4,
            toughness: 5,
        }),
    ])];
}
