// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Dragon {4}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Poison Breath — When this creature enters, until end of turn, whenever a creature an opponent
//! controls is dealt damage, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a creature an opponent controls is dealt damage": once for each creature, however many
/// sources damage it at one time.
static POISONED: Trigger = Trigger::is_dealt_damage(
    Subject::A(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])),
    false,
)
.until(Duration::EndOfTurn);

pub static CARD: CardDef = Printed::GreenDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&grant_trigger(1)),
        Ability::triggered(&POISONED).effect(&destroy(that_card())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Poison Breath")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::GreenDragon;
    const MANA_AND_GIANT: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Mountain,
        Card::Mountain,
        Card::HillGiant,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The Dragon has left the battlefield before the damage is dealt, and the ability it left
        // behind still destroys the creature. Damage to a creature of its controller does nothing.
        Scenario::new("Green Dragon destroys an opponent's creature dealt damage this turn")
            .interaction(&[Card::Murder, Card::Shock])
            .battlefield(P0, MANA_AND_GIANT)
            .battlefield(P1, &[Card::CrawWurm, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[DRAGON, Card::Shock, Card::Shock])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(DRAGON),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                THEM.targets(DRAGON),
                Resolve,
                ME.has(Zone::Graveyard, DRAGON, 1),
                ME.casts(Card::Shock),
                ME.targets(Card::HillGiant),
                Resolve,
                stack(0),
                ME.controls(Card::HillGiant, 1),
                ME.casts(Card::Shock),
                ME.targets(Card::CrawWurm),
                Resolve,
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Card::CrawWurm, 1),
            ]),
        Scenario::new("Green Dragon destroys an opposing blocker dealt combat damage")
            .battlefield(P0, MANA_AND_GIANT)
            .battlefield(P1, &[Card::CrawWurm])
            .hand(P0, &[DRAGON])
            .actions(&[
                ME.casts(DRAGON),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::HillGiant),
                THEM.chooses(DecisionKind::Blocker, Card::CrawWurm),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Card::CrawWurm, 1),
            ]),
    ];
}
