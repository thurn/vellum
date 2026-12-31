// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetsuo, Imperial Champion {U}{B}{R}
//! Legendary Creature — Human Samurai, 3/3
//!
//! Whenever Tetsuo attacks, if it's equipped, choose one —
//! • Tetsuo deals damage equal to the greatest mana value among Equipment attached to it to any
//! target.
//! • You may cast an instant or sorcery spell from your hand with mana value less than or equal to
//! the greatest mana value among Equipment attached to Tetsuo without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The greatest mana value among Equipment attached to it."
const GREATEST: Amount = Amount::Greatest(
    Stat::ManaValue,
    &permanents(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::AttachedTo(&Objects::This),
    ])),
);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: GREATEST,
        },
        &[TargetSpec::any_target()],
    ),
    Mode::new(
        &Effect::MayCast {
            player: you(),
            card: cards_in(Zone::Hand, &Players::You, Filter::Any),
            terms: &const { CastTerms::FREE.spells(const { &instant_or_sorcery() }) },
            // "Mana value X or less" is less than X plus one.
            free_below: Some(Amount::Plus(1, &GREATEST)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
        &[],
    ),
]);

pub static CARD: CardDef = Printed::TetsuoImperialChampion
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Is(Objects::This, Filter::Equipped))
        .choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Tetsuo attacking equipped deals damage by the Equipment's mana value beside Brokers Initiate")
.interaction(&[Card::BarbedBattlegear, Card::BrokersInitiate, Card::CivicSaber])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::TetsuoImperialChampion, Card::BrokersInitiate, Card::CivicSaber, Card::BarbedBattlegear, Card::Swamp, Card::Swamp, Card::Swamp])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::activate(P0, Card::BarbedBattlegear, 1),
        Action::choose(P0, DecisionKind::Target, Card::BrokersInitiate),
        Action::activate(P0, Card::CivicSaber, 1),
        Action::choose(P0, DecisionKind::Target, Card::TetsuoImperialChampion),
        Action::choose(P0, DecisionKind::Attacker, Card::TetsuoImperialChampion),
        Action::choose(P0, DecisionKind::Attacker, Card::BrokersInitiate),
        Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Life { player: P1, life: 9 }),
    ]),
    ];
}
