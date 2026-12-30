// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilhelt, the Rotcleaver {2}{U}{B}
//! Legendary Creature — Zombie Warrior, 3/3
//!
//! Whenever another Zombie you control dies, if it didn't have decayed, create a 2/2 black Zombie
//! creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
//! At the beginning of your end step, you may sacrifice a Zombie. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WilheltTheRotcleaver
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Keywords(Keywords::DECAYED),
            )))
            .effect(&create_tokens(you(), &ZOMBIE_DECAYED, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Zombie), 1),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILHELT: &str = Card::WilheltTheRotcleaver;
    const CORPSE: &str = Card::WalkingCorpse;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("a Zombie that dies with decayed leaves no new one")
            .interaction(&[CORPSE])
            .battlefield(P0, &[WILHELT, CORPSE])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.picks(CORPSE),
                Resolve,
                ME.controls("Zombie Token", 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.picks("Zombie Token"),
                ME.controls("Zombie Token", 0),
                stack(0),
            ]),
        Scenario::setup()
            .titled("a decayed Zombie can't block and is sacrificed after it attacks")
            .interaction(&[CORPSE])
            .battlefield(P0, &[WILHELT, CORPSE])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.picks(CORPSE),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                // Wilhelt and Done are offered, and never the decayed Zombie.
                ME.deciding(DecisionKind::Blocker, 2),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with("Zombie Token"),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                stack(1),
                Resolve,
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(18),
                stack(1),
                Resolve,
                ME.controls("Zombie Token", 0),
                stack(0),
            ]),
    ];
}
