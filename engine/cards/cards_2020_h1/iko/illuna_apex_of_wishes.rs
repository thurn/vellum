// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuna, Apex of Wishes {2}{G}{U}{R}
//! Legendary Creature — Beast Elemental Dinosaur, 6/6
//!
//! Mutate {3}{R/G}{U}{U} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Flying, trample
//! Whenever this creature mutates, exile cards from the top of your library until you exile a
//! nonland permanent card. Put that card onto the battlefield or into your hand.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllunaApexOfWishes
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&Effect::ExileUntil {
            player: Players::You,
            matching: ExileMatch::Card {
                filter: Filter::All(&[Filter::Types(Types::PERMANENT), nonland()]),
                below: None,
            },
            when_found: &one_of(&[
                put_onto_battlefield(&onto_battlefield(those())),
                return_to_hand(those()),
            ]),
        }),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{R/G}{U}{U}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use vellum_card::{Castings, FaceIx};

    use crate::prelude::*;

    const ILLUNA: &str = Card::IllunaApexOfWishes;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("mutating exiles past a land and an instant and takes the creature into hand")
        .battlefield(
            P0,
            &[
                Prop::Vanilla,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Forest,
            ],
        )
        .hand(P0, &[ILLUNA])
        .library(
            P0,
            &[
                Card::Island,
                Prop::UntargetedSpell,
                Prop::Flier,
                Card::Island,
            ],
        )
        .actions(&[
            // Cast for its mutate cost, the first casting option.
            Action::Cast {
                player: P0,
                card: ILLUNA,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            // Put it on top.
            ME.yes(),
            Resolve,
            // The second of the two: into the hand.
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.has(Zone::Hand, Prop::Flier, 1),
            ME.has(Zone::Exile, Card::Island, 1),
            ME.has(Zone::Exile, Prop::UntargetedSpell, 1),
        ])];
}
