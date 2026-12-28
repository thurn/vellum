// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Bluff {R}{R}
//! Instant
//!
//! Choose target noncreature spell an opponent controls. That player may exile it. If they don't,
//! you may cast a noncreature spell from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE: Filter = Filter::Not(&Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::BrazenBluff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[NONCREATURE, Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&sequence(&[
            may(Players::ControllerOf(target()), &exile(target())),
            if_then(
                Condition::Not(&Condition::Did),
                &may_cast_on(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    &CastTerms::FREE.spells(&NONCREATURE),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::BrazenBluff;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a declined exile lets you cast a noncreature spell for free")
                .hand(P0, &[SELF, Prop::Vanilla, Prop::Artifact])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Mountain, Card::Island, Card::Island],
                )
                .hand(P1, &[Prop::Instant])
                .battlefield(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Prop::Vanilla),
                    THEM.casts(Prop::Instant),
                    ME.casts(SELF),
                    THEM.no(),
                    ME.chooses(DecisionKind::CastOffer, Prop::Artifact),
                    Resolve,
                    ME.controls(Prop::Artifact, 1),
                ]),
        ];
}
