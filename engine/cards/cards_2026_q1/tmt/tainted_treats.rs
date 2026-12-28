// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Treats {1}{B}{G}
//! Instant
//!
//! Destroy target artifact or creature. If its mana value was 4 or less, create a Food token. (It's
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TaintedTreats
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(4),
                ),
                &create_tokens(you(), &FOOD, 1),
            ),
        ]))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREATS: &str = Card::TaintedTreats;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tainted Treats makes no Food once its target is gone")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[TREATS, TREATS])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(TREATS),
                    ME.casts(TREATS),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Graveyard, TREATS, 2),
                    ME.controls("Food Token", 1),
                ]),
        ];
}
