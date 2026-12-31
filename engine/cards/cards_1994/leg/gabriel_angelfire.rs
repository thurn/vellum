// Generated from the card store by `just card header`: notes go below the end marker.
//! Gabriel Angelfire {3}{G}{G}{W}{W}
//! Legendary Creature — Angel, 4/4
//!
//! At the beginning of your upkeep, choose flying, first strike, trample, or rampage 3. Gabriel
//! Angelfire gains that ability until your next upkeep. (Whenever a creature with rampage 3 becomes
//! blocked, it gets +3/+3 until end of turn for each creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GabrielAngelfire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&one_of(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::UntilYourNextUpkeep,
            ),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::UntilYourNextUpkeep,
            ),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::UntilYourNextUpkeep,
            ),
            modify(
                this(),
                &[Modification::grant(0)],
                Duration::UntilYourNextUpkeep,
            ),
        ])),
    ])
    .grants(&[Ability::rampage(3)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GABRIEL: &str = Card::GabrielAngelfire;

    pub const SCENARIOS: &[Scenario] = &[
        // The fourth ability offered is rampage 3, which two blockers trigger once. The choice
        // made in this upkeep lasts until the next one.
        Scenario::new("Gabriel Angelfire keeps the rampage 3 chosen at upkeep")
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GABRIEL])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                THEM.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GABRIEL),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(2, TurnStep::DeclareBlockers),
                Resolve,
                ME.pt(GABRIEL, 7, 7),
            ]),
    ];
}
