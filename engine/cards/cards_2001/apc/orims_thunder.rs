// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Thunder {2}{W}
//! Instant
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Destroy target artifact or enchantment. If this spell was kicked, it deals damage equal to that
//! permanent's mana value to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrimsThunder
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT))),
            TargetSpec::creature().if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::DealDamage {
                    to: Recipients::Permanents(nth_target(1)),
                    amount: Amount::ManaValue(target()),
                },
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THUNDER: &str = Card::OrimsThunder;
    const STONE: &str = Prop::Artifact;
    const VICTIM: &str = Prop::Vanilla;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: THUNDER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Orim's Thunder kicked deals the destroyed artifact's mana value in damage",
    )
    .hand(P0, &[THUNDER])
    .battlefield(
        P0,
        &[Card::Plains, Card::Plains, Card::Plains, Card::Mountain],
    )
    .battlefield(P1, &[STONE, VICTIM, Prop::Flier])
    .actions(&[
        KICKED,
        ME.targets(VICTIM),
        Resolve,
        THEM.has(Zone::Graveyard, STONE, 1),
        THEM.has(Zone::Graveyard, VICTIM, 1),
    ])];
}
