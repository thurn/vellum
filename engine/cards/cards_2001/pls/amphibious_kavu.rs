// Generated from the card store by `just card header`: notes go below the end marker.
//! Amphibious Kavu {2}{G}
//! Creature — Kavu, 2/2
//!
//! Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures,
//! this creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmphibiousKavu
    .abilities(&[Ability::triggered(
        &Trigger::blocks_or_becomes_blocked_by_one_or_more_of(
            vellum_card::Subject::This,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLUE.union(Colors::BLACK)),
            ]),
        ),
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A blue and a black blocker give +3/+3 once")
            .interaction(&[Card::MerfolkOfThePearlTrident, Card::ScatheZombies])
            .battlefield(P0, &[Card::AmphibiousKavu])
            .battlefield(
                P1,
                &[Card::MerfolkOfThePearlTrident, Card::ScatheZombies],
            )
            .actions(&[
                ME.attacks_with(Card::AmphibiousKavu),
                THEM.chooses(DecisionKind::Blocker, Card::MerfolkOfThePearlTrident),
                THEM.chooses(DecisionKind::Blocker, Card::ScatheZombies),
                Resolve,
                ME.pt(Card::AmphibiousKavu, 5, 5),
            ]),
    ];
}
