// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Assault {2}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, create a 1/1 red Goblin creature token with haste.
//! Goblin creatures attack each combat if able.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Goblin Assault
static GOBLIN: CardDef = Token::GoblinToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef =
    Printed::GoblinAssault
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &GOBLIN, 1)),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Goblin),
                ]))),
                when: When::AsUsual,
            }),
        ])
        .card()
        .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSAULT: &str = Card::GoblinAssault;
    const GOBLIN: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "another player's Goblins must attack too, and their other creatures not",
            )
            .interaction(&[GOBLIN])
            .hand(P0, &[ASSAULT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[GOBLIN, Prop::Vanilla])
            .actions(&[
                ME.casts(ASSAULT),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Either creature, and no end before the Goblin attacks.
                THEM.deciding(DecisionKind::Attacker, 2),
                THEM.attacks_with(GOBLIN),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        ];
}
