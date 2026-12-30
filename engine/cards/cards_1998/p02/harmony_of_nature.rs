// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmony of Nature {2}{G}
//! Sorcery
//!
//! Tap any number of untapped creatures you control. You gain 4 life for each creature tapped this
//! way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmonyOfNature
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Tapped),
                Filter::Whose(&Players::You),
            ])),
            Prompt::new(Purpose::Choose),
        ),
        Effect::Tap(those()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(4, &Amount::ThatMany),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only the chosen untapped creatures are tapped and counted")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Prop::Flier,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::HarmonyOfNature])
            .actions(&[
                ME.casts(Card::HarmonyOfNature),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Prop::GreenCreature),
                ME.done_picking(),
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Prop::GreenCreature, 1),
                ME.tapped(Prop::Flier, 0),
                THEM.tapped(Prop::Vanilla, 0),
                ME.life(28),
            ]),
        Scenario::new("Choosing no creature gains no life")
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Prop::Vanilla],
            )
            .hand(P0, &[Card::HarmonyOfNature])
            .actions(&[
                ME.casts(Card::HarmonyOfNature),
                Resolve,
                ME.done_picking(),
                ME.tapped(Prop::Vanilla, 0),
                ME.life(20),
            ]),
    ];
}
