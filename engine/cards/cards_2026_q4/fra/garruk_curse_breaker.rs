// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Curse Breaker {3}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 5
//!
//! Whenever a creature you control with power 4 or greater enters, draw a card.
//! +2: Untap up to two target lands.
//! −3: Create a 4/4 green Beast creature token with trample.
//! −4: Until your next turn, whenever one or more creatures attack one of your opponents, those
//! creatures get +2/+2 and gain trample until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

const BIG_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

const OPPONENT_ATTACKED: Trigger = Trigger::attack_with(
    Players::EachPlayer,
    Filter::Any,
    Declared::ANY.at_an_opponent(),
)
.until(Duration::UntilYourNextTurn);

pub static CARD: CardDef = Printed::GarrukCurseBreaker
    .abilities(&[
        Ability::triggered(&BIG_CREATURE_ENTERS).effect(&draw(you(), 1)),
        Ability::loyalty(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
        Ability::loyalty(-3).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::loyalty(-4).effect(&grant_trigger(4)),
        Ability::triggered(&OPPONENT_ATTACKED).effect(&modify(
            Objects::Carried,
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARRUK: &str = Card::GarrukCurseBreaker;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Attackers of each opponent grow until your next turn, whoever controls them",
    )
    .seats(3)
    .battlefield(P0, &[GARRUK, Prop::Vanilla, Prop::GreenCreature])
    .battlefield(P1, &[Prop::GreenWhiteCreature])
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[Card::Island, Card::Island])
    .library(P2, &[Card::Island, Card::Island])
    .actions(&[
        ME.activates(GARRUK, 3),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        attacks(ME, THEM),
        ME.attacks_with(Prop::GreenCreature),
        attacks(ME, Player(P2)),
        ME.chooses(DecisionKind::TriggerOrder, GARRUK),
        stack(2),
        Resolve,
        Resolve,
        ME.pt(Prop::Vanilla, 4, 3),
        ME.pt(Prop::GreenCreature, 4, 4),
        ME.passes(),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        // An opponent who attacks another opponent grows too.
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(Prop::GreenWhiteCreature),
        attacks(THEM, Player(P2)),
        stack(1),
        Resolve,
        THEM.pt(Prop::GreenWhiteCreature, 5, 5),
    ])];
}
