// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska the Unseen {3}{B}{G}
//! Legendary Planeswalker — Vraska, loyalty 5
//!
//! +1: Until your next turn, whenever a creature deals combat damage to Vraska, destroy that
//! creature.
//! −3: Destroy target nonland permanent.
//! −7: Create three 1/1 black Assassin creature tokens with "Whenever this token deals combat
//! damage to a player, that player loses the game."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
// Token printings as made by: Vraska the Unseen
static ASSASSIN: CardDef = Token::AssassinToken
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&lose_game(that_player())),
    ])
    .card();

pub static CARD: CardDef = Printed::VraskaTheUnseen
    .abilities(&[
        Ability::loyalty(1).effect(&grant_trigger(3)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &ASSASSIN, 3)),
        Ability::triggered(
            &Trigger::is_dealt_damage_by_each_source(Subject::This, true)
                .until(Duration::UntilYourNextTurn),
        )
        .effect(&destroy(that_card())),
    ])
    .card()
    .creating(&[&ASSASSIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Vraska the Unseen destroys a combat attacker but not Cinder Pyromancer for its ping",
    )
    .interaction(&[Card::BalduvianBears, Card::CinderPyromancer])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(P0, &[Card::VraskaTheUnseen])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::BalduvianBears, Card::CinderPyromancer])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::activate(P0, Card::VraskaTheUnseen, 0),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::VraskaTheUnseen,
            kind: CounterKind::Loyalty,
            count: 6,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::BalduvianBears,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::CinderPyromancer,
            count: 1,
        }),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::choose(P1, DecisionKind::Attacker, Card::BalduvianBears),
        Action::choose(P1, DecisionKind::AttackTarget, Card::VraskaTheUnseen),
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::BalduvianBears,
            count: 0,
        }),
        Action::activate(P1, Card::CinderPyromancer, 0),
        Action::choose(P1, DecisionKind::Target, Card::VraskaTheUnseen),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::VraskaTheUnseen,
            kind: CounterKind::Loyalty,
            count: 4,
        }),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::CinderPyromancer,
            count: 1,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::VraskaTheUnseen,
            kind: CounterKind::Loyalty,
            count: 3,
        }),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::Upkeep,
        },
    ])];
}
