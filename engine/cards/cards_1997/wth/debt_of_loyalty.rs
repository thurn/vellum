// Generated from the card store by `just card header`: notes go below the end marker.
//! Debt of Loyalty {1}{W}{W}
//! Instant
//!
//! Regenerate target creature. You gain control of that creature if it regenerates this way.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DebtOfLoyalty
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&regenerate_then(target(), 1)),
        Ability::replacing(&Replacement::IF_REGENERATED).effect(&modify(
            carried_object(),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::GrizzlyBears;

    const fn shielded(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::Murder, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[BEARS, Card::Plains])
            .hand(
                P0,
                &[
                    Card::DebtOfLoyalty,
                    Card::LightningBolt,
                    Card::Murder,
                    Card::Murder,
                ],
            )
            .hand(P1, &[Prop::Regeneration])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Lethal damage destroys the creature, the shield replaces that, and control changes.
        shielded("you gain control of the creature that Debt of Loyalty regenerates").actions(&[
            ME.casts(Card::DebtOfLoyalty),
            Resolve,
            ME.controls(BEARS, 0),
            ME.casts(Card::LightningBolt),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
        ]),
        // The creature's controller uses the other shield first, and Debt of Loyalty's waits.
        shielded("another shield leaves control alone, and Debt of Loyalty's waits").actions(&[
            ME.casts(Card::DebtOfLoyalty),
            Resolve,
            ME.passes(),
            THEM.casts(Prop::Regeneration),
            Resolve,
            ME.casts(Card::Murder),
            Resolve,
            THEM.answers(DecisionKind::ChooseObject, Pick::Done),
            THEM.controls(BEARS, 1),
            THEM.tapped(BEARS, 1),
            ME.casts(Card::Murder),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
        // The same choice where a state-based action destroys the creature.
        shielded("the creature's controller may use Debt of Loyalty's shield").actions(&[
            ME.casts(Card::DebtOfLoyalty),
            Resolve,
            ME.passes(),
            THEM.casts(Prop::Regeneration),
            Resolve,
            ME.casts(Card::LightningBolt),
            ME.targets(BEARS),
            Resolve,
            THEM.picks(Card::DebtOfLoyalty),
            ME.controls(BEARS, 1),
        ]),
        // The spell's card is back in a hand, so the creature stands for its shield in the choice.
        shielded("Debt of Loyalty's shield is told apart once its card is gone")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(
                P0,
                &[Card::DebtOfLoyalty, Card::Regrowth, Card::LightningBolt],
            )
            .interaction(&[Card::Regrowth, Card::LightningBolt])
            .actions(&[
                ME.casts(Card::DebtOfLoyalty),
                Resolve,
                ME.casts(Card::Regrowth),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Regeneration),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                THEM.answers(DecisionKind::ChooseObject, Pick::Done),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
