// Generated from the card store by `just card header`: notes go below the end marker.
//! Mangara's Equity {1}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose black or red.
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {1}{W}.
//! Whenever a creature of the chosen color deals damage to you or a white creature you control,
//! this enchantment deals that much damage to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

/// "A creature of the chosen color".
const DEALER: Subject = Subject::A(Filter::All(&[
    creature(),
    Filter::Chosen(ChosenKind::Color),
]));

/// "This enchantment deals that much damage to that creature": the creature that dealt damage to you.
static DEAL_BACK_TO_IT: Effect = Effect::DealDamage {
    to: Recipients::Permanents(Objects::TriggeredOn),
    amount: Amount::Carried,
};

static YOUR_WHITE_CREATURE: Filter = Filter::All(&[
    creature(),
    Filter::Colors(Colors::WHITE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef =
    Printed::MangarasEquity
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters_among(
                ChosenKind::Color,
                &BLACK_OR_RED,
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}{W}"))),
            Ability::triggered(&Trigger::deals_damage_to(DEALER, Players::You, false))
                .effect(&DEAL_BACK_TO_IT),
            Ability::triggered(&Trigger::deals_damage(
                DEALER,
                Dealing::Any,
                DealtTo::Permanent(&YOUR_WHITE_CREATURE),
            ))
            .effect(&damage_from(
                this(),
                &Recipients::Permanents(that_source()),
                Amount::Carried,
            )),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EQUITY: &str = Card::MangarasEquity;
    const GOBLIN: &str = Card::GoblinBalloonBrigade;

    const JUDGING: Scenario = Scenario::setup()
        .interaction(&[GOBLIN])
        .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
        .hand(P0, &[EQUITY])
        .battlefield(P1, &[GOBLIN])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        JUDGING
            .titled("a red creature that damages you is dealt as much damage")
            .actions(&[
                ME.casts(EQUITY),
                Resolve,
                // Black and red, and no other color.
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.chooses_color(Colors::RED),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                THEM.attacks_with(GOBLIN),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
                THEM.has(Zone::Graveyard, GOBLIN, 1),
            ]),
        JUDGING
            .titled("a creature of the other color is dealt none")
            .actions(&[
                ME.casts(EQUITY),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                THEM.attacks_with(GOBLIN),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
                THEM.controls(GOBLIN, 1),
            ]),
    ];
}
