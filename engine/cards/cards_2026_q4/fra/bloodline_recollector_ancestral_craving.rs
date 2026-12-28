// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Recollector {1}{B}
//! Creature — Vampire Warlock, 2/2
//!
//! At the beginning of each end step, if three or more creatures died this turn, this creature
//! becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares
//! it.)
//!
//! Ancestral Craving {B}
//! Instant
//!
//! Target player draws three cards and loses 3 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BloodlineRecollectorAncestralCraving,
    PrintedShape::BloodlineRecollector,
    &[
        Printed::BloodlineRecollector.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&Effect::SetPrepared {
            objects: this(),
            prepared: true,
        })]),
        Printed::AncestralCraving.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 3),
                lose_life(target_player(), 3),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::BloodlineRecollectorAncestralCraving;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Three creature deaths prepare Bloodline Recollector at the end step")
                .interaction(&[Card::LightningBolt])
                .hand(P0, &[Card::LightningBolt; 3])
                .battlefield(
                    P0,
                    &[
                        CARD_NAME,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla; 3])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(Card::LightningBolt),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(Card::LightningBolt),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Exile, "Ancestral Craving", 1),
                    ME.casts_face("Ancestral Craving", FaceIx::BACK),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    THEM.has_cards(Zone::Hand, 3),
                ]),
        ];
}
