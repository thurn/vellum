// Generated from the card store by `just card header`: notes go below the end marker.
//! Nested Ghoul {3}{B}{B}
//! Creature — Phyrexian Zombie Warrior, 4/2
//!
//! Whenever a source deals damage to this creature, create a 2/2 black Phyrexian Zombie creature
//! token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::Subject;

use crate::prelude::*;

// Token printings as made by: Nested Ghoul
static PHYREXIAN_ZOMBIE: CardDef = Token::PhyrexianZombieToken.card();

pub static CARD: CardDef = Printed::NestedGhoul
    .abilities(
        &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            Subject::This,
            false,
        ))
        .effect(&create_tokens(you(), &PHYREXIAN_ZOMBIE, 1))],
    )
    .card()
    .creating(&[&PHYREXIAN_ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOUL: &str = Card::NestedGhoul;
    const ZOMBIE: &str = "Phyrexian Zombie Token";

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "the ability will trigger for each source dealing damage to Nested Ghoul".
        Scenario::new("Two blockers that deal damage at once make two tokens")
            .battlefield(P0, &[GHOUL])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(GHOUL),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                ME.chooses(DecisionKind::TriggerOrder, GHOUL),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, GHOUL, 1),
                ME.controls(ZOMBIE, 2),
            ]),
        // Ruling: "Nested Ghoul's ability will trigger if a source with infect deals damage to it."
        Scenario::new("A source with infect makes a token")
            .interaction(&[Card::GlistenerElf])
            .battlefield(P0, &[Card::GlistenerElf])
            .battlefield(P1, &[GHOUL])
            .actions(&[
                ME.attacks_with(Card::GlistenerElf),
                THEM.chooses(DecisionKind::Blocker, GHOUL),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.counters(GHOUL, CounterKind::MinusOne, 1),
                THEM.controls(ZOMBIE, 1),
            ]),
    ];
}
