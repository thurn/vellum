// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallax Tide {2}{U}{U}
//! Enchantment
//!
//! Fading 5 (This enchantment enters with five fade counters on it. At the beginning of your
//! upkeep, remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this enchantment: Exile target land.
//! When this enchantment leaves the battlefield, each player returns to the battlefield all cards
//! they own exiled with it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURN_OWN: Effect = Effect::OwnersPut(&return_to_battlefield(Objects::Matching(
    &Objects::ExiledWithThis,
    Filter::Owned(&Players::EachPlayer),
)));

pub static CARD: CardDef = Printed::ParallaxTide
    .abilities(&[
        Ability::fading(5),
        Ability::fading_upkeep(),
        Ability::activated(Cost::part(&CostPart::remove(CounterKind::Fade)))
            .effect(&exile_linked(target()))
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&Trigger::LEAVES).effect(&RETURN_OWN),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::ParallaxTide;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Parallax Tide keeps a land exiled after its leave trigger resolved")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Island; 4])
                .battlefield(
                    P1,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Forest,
                        Card::Mountain,
                    ],
                )
                .hand(P1, &[Prop::Removal])
                .actions(&[
                    ME.casts(CARD_NAME),
                    Resolve,
                    ME.activates(CARD_NAME, 2),
                    ME.targets(Card::Forest),
                    Resolve,
                    ME.activates(CARD_NAME, 2),
                    ME.targets(Card::Mountain),
                    ME.passes(),
                    THEM.casts(Prop::Removal),
                    Resolve,
                    ME.has(Zone::Hand, CARD_NAME, 1),
                    Resolve,
                    Resolve,
                    THEM.controls(Card::Forest, 1),
                    THEM.controls(Card::Mountain, 0),
                    THEM.has(Zone::Exile, Card::Mountain, 1),
                ]),
        ];
}
