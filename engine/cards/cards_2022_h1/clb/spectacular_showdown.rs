// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacular Showdown {1}{R}
//! Sorcery
//!
//! Put a double strike counter on target creature, then goad each creature that had a double strike
//! counter put on it this way. (Until your next turn, those creatures attack each combat if able
//! and attack a player other than you if able.)
//! Overload {4}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target"
//! in its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CastingOption;

static GOAD_COUNTERED: Effect = goad(Objects::Matching(&Objects::GotCounters, creature()));

pub static CARD: CardDef = Printed::SpectacularShowdown
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::DoubleStrike, 1),
                GOAD_COUNTERED,
            ])),
        Ability::spell().effect(&sequence(&[
            add_counters(
                permanents(Filter::Types(Types::CREATURE)),
                CounterKind::DoubleStrike,
                1,
            ),
            GOAD_COUNTERED,
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::overload(mana("{4}{R}{R}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHOWDOWN: &str = Card::SpectacularShowdown;

    const LANDS: &[&str] = &[
        Card::Forest,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the creature that got the double strike counter must attack")
            .battlefield(P0, LANDS)
            .hand(P0, &[SHOWDOWN])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(SHOWDOWN),
                Resolve,
                // A lone creature that must attack is declared without a decision.
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(16),
            ]),
        // The creature got a counter from this player earlier in the turn, but none this way.
        Scenario::new("a creature that can't get the counter is not goaded")
            .interaction(&[Card::Solemnity, Card::Battlegrowth])
            .battlefield(P0, LANDS)
            .hand(P0, &[Card::Battlegrowth, Card::Solemnity, SHOWDOWN])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                Resolve,
                ME.casts(Card::Solemnity),
                Resolve,
                ME.casts(SHOWDOWN),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.deciding(DecisionKind::Attacker, 2),
            ]),
    ];
}
