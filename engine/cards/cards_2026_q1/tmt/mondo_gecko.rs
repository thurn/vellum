// Generated from the card store by `just card header`: notes go below the end marker.
//! Mondo Gecko {1}{U}{U}
//! Legendary Creature — Lizard Mutant, 2/3
//!
//! {1}, Discard a card: Until end of turn, Mondo Gecko becomes the color of your choice and gains
//! hexproof from that color.
//! Whenever Mondo Gecko deals combat damage to a player, draw a card for each color among
//! permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MondoGecko
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)])).effect(
            &sequence(&[
                choose_value(you(), ChosenKind::Color),
                modify(
                    this(),
                    &[
                        Modification::Chosen {
                            kind: ChosenKind::Color,
                            set: true,
                        },
                        Modification::HexproofFromChosenColor,
                    ],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GECKO: &str = Card::MondoGecko;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("one color pick recolors Mondo Gecko")
            .battlefield(P0, &[GECKO, Card::Island])
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.activates(GECKO, 0),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.colored(Zone::Battlefield, GECKO, Colors::RED),
            ])];
}
