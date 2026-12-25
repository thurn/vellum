// Generated from the card store by `just card header`: notes go below the end marker.
//! Investigator's Journal {2}
//! Artifact — Book Clue
//!
//! This artifact enters with a number of suspect counters on it equal to the greatest number of
//! creatures a player controls.
//! {2}, {T}, Remove a suspect counter from this artifact: Draw a card.
//! {2}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvestigatorsJournal
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Suspect,
            &Amount::Most(
                Players::EachPlayer,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Suspect)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOURNAL: &str = Card::InvestigatorsJournal;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Investigator's Journal counts the creatures of the player who has the most",
    )
    .battlefield(P0, &[Prop::GreenCreature, Card::Forest, Card::Forest])
    .battlefield(
        P1,
        &[
            Prop::GreenCreature,
            Prop::GreenCreature,
            Prop::GreenCreature,
        ],
    )
    .hand(P0, &[JOURNAL])
    .actions(&[
        ME.casts(JOURNAL),
        Resolve,
        ME.counters(JOURNAL, CounterKind::Suspect, 3),
    ])];
}
