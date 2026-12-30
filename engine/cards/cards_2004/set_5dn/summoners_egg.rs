// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoner's Egg {4}
//! Artifact Creature — Egg, 0/4
//!
//! Imprint — When this creature enters, you may exile a card from your hand face down.
//! When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the
//! battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonersEgg
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(those()),
            )),
        ]))
        .imprint(),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            turn_face_up(exiled_with_this()),
            put_onto_battlefield(&onto_battlefield_under(
                matching(&exiled_with_this(), creature()),
                you(),
            )),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EGG: &str = Card::SummonersEgg;

    const fn hatches(title: &'static str) -> Scenario {
        Scenario::new(title)
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        hatches("Summoner's Egg puts the creature card it hid onto the battlefield")
            .hand(P0, &[EGG, Card::Murder, Prop::Vanilla])
            .actions(&[
                ME.casts(EGG),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(Prop::Vanilla),
                ME.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        hatches("Summoner's Egg leaves a card that is no creature in exile")
            .hand(P0, &[EGG, Card::Murder, Prop::Artifact])
            .actions(&[
                ME.casts(EGG),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(Prop::Artifact),
                ME.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Prop::Artifact, 1),
                ME.controls(Prop::Artifact, 0),
            ]),
    ];
}
