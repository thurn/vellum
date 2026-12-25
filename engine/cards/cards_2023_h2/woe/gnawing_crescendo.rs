// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnawing Crescendo {2}{R}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn. Whenever a nontoken creature you control dies
//! this turn, create a 1/1 black Rat creature token with "This token can't block."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gnawing Crescendo
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::GnawingCrescendo
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                    Filter::Whose(&Players::You),
                ])),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens(you(), &RAT, 1)),
    ])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Cast on the opponent's turn. A creature that enters afterwards gets no bonus, but its
        // death still makes a Rat. The opponent's creature dies in the same combat and makes none.
        Scenario::new("Gnawing Crescendo makes a Rat for a creature that entered after it")
            .hand(P0, &[Card::GnawingCrescendo, Prop::FlashCreature])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.casts(Card::GnawingCrescendo),
                Resolve,
                THEM.passes(),
                ME.casts(Prop::FlashCreature),
                ME.pt(Prop::FlashCreature, 3, 2),
                ME.chooses(DecisionKind::Blocker, Prop::FlashCreature),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.controls("Rat Token", 1),
                THEM.controls("Rat Token", 0),
            ]),
    ];
}
