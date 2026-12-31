// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Protection: Green {1}{W}
//! Enchantment
//!
//! {1}: The next time a green source of your choice would deal damage to you this turn, prevent
//! that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfProtectionGreen
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Colors(Colors::GREEN)),
            PreventSide::To,
            false,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Circle of Protection: Green doesn't prevent Lightning Bolt's damage")
                .interaction(&[Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::CircleOfProtectionGreen, Card::Plains])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::cast(P1, Card::LightningBolt),
                    Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::activate(P0, Card::CircleOfProtectionGreen, 0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 17,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Plains,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Plains,
                        count: 0,
                    }),
                ]),
        ];
}
