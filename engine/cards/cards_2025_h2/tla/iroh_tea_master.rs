// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroh, Tea Master {1}{R}{W}
//! Legendary Creature — Human Citizen Ally, 2/2
//!
//! When Iroh enters, create a Food token.
//! At the beginning of combat on your turn, you may have target opponent gain control of target
//! permanent you control. When you do, create a 1/1 white Ally creature token. Put a +1/+1 counter
//! on that token for each permanent you own that your opponents control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static ALLY: CardDef = Token::AllyToken.card();

/// The permanents you own that your opponents control.
static GIVEN_AWAY: Objects = permanents(Filter::All(&[
    Filter::Owned(&Players::You),
    Filter::Whose(&Players::EachOpponent),
]));

static GIVE: Effect = sequence(&[
    modify(
        nth_target(1),
        &[Modification::ControlBy(&target_player())],
        Duration::Indefinite,
    ),
    reflexive(Condition::Did, 2),
]);

static ALLY_WITH_COUNTERS: Effect = sequence(&[
    create_tokens(you(), &ALLY, 1),
    Effect::AddCounters {
        objects: those(),
        kind: CounterKind::PlusOne,
        count: Amount::Count(&GIVEN_AWAY),
    },
]);

pub static CARD: CardDef = Printed::IrohTeaMaster
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::permanent(Filter::Whose(&Players::You)),
            ])
            .effect(&may(you(), &GIVE)),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&ALLY_WITH_COUNTERS),
    ])
    .card()
    .creating(&[&FOOD, &ALLY]);
