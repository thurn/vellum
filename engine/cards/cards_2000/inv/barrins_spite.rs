// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin's Spite {2}{U}{B}
//! Sorcery
//!
//! Choose two target creatures controlled by the same player. Their controller chooses and
//! sacrifices one of them. Return the other to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIRST: Objects = target();
const SECOND: Objects = nth_target(1);
const BOTH: Objects = Objects::And(&FIRST, &SECOND);

pub static CARD: CardDef = Printed::BarrinsSpite
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().controlled_by_target(0),
        ])
        // The choice is remembered before the sacrifice, so that a controller who can't
        // sacrifice still gets back only the creature that wasn't chosen (CR 609.3).
        .effect(&sequence(&[
            choose(
                Players::ControllerOf(BOTH),
                BOTH,
                Prompt::new(Purpose::Sacrifice).most(1),
            ),
            if_else(
                Condition::Is(those(), Filter::OneOf(&FIRST)),
                &sequence(&[sacrifice(FIRST), return_to_hand(SECOND)]),
                &sequence(&[sacrifice(SECOND), return_to_hand(FIRST)]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a returned token is gone for good")
            .interaction(&[Card::SaprolingInfestation])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::BarrinsSpite])
            .battlefield(P1, &[Card::GrizzlyBears, Card::SaprolingInfestation])
            .permanents(P1, &[Permanent::token("Saproling Token")])
            .actions(&[
                ME.casts(Card::BarrinsSpite),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                THEM.picks(Card::GrizzlyBears),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.controls("Saproling Token", 0),
            ]),
        Scenario::new("only the creature still there is sacrificed, and nothing returns")
            .interaction(&[Card::Boomerang])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::BarrinsSpite, Card::Boomerang])
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[
                ME.casts(Card::BarrinsSpite),
                ME.targets(Card::GrizzlyBears),
                ME.casts(Card::Boomerang),
                ME.targets(Card::HillGiant),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.has(Zone::Hand, Card::HillGiant, 1),
            ]),
        Scenario::new("a controller who can't sacrifice gets back only the other creature")
            .interaction(&[Card::TajuruPreserver])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::BarrinsSpite])
            .battlefield(
                P1,
                &[Card::GrizzlyBears, Card::HillGiant, Card::TajuruPreserver],
            )
            .actions(&[
                ME.casts(Card::BarrinsSpite),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::HillGiant),
                Resolve,
                THEM.picks(Card::GrizzlyBears),
                THEM.controls(Card::GrizzlyBears, 1),
                THEM.has(Zone::Hand, Card::HillGiant, 1),
            ]),
    ];
}
