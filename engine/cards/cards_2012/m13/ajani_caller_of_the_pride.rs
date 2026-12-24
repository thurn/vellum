// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Caller of the Pride {1}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +1: Put a +1/+1 counter on up to one target creature.
//! −3: Target creature gains flying and double strike until end of turn.
//! −8: Create X 2/2 white Cat creature tokens, where X is your life total.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Ajani, Caller of the Pride
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::AjaniCallerOfThePride
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
                )],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-8))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &CAT,
                Amount::Life(Players::You),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AJANI: &str = Card::AjaniCallerOfThePride;

    pub const SCENARIOS: &[Scenario] = &[
        // X is the controller's life total, not the opponent's.
        Scenario::new("Ajani's -8 counts your own life total")
            .permanents(
                P0,
                &[Permanent::new(AJANI).counters(CounterKind::Loyalty, 8)],
            )
            .life(P0, 3)
            .actions(&[
                ME.activates(AJANI, 2),
                Resolve,
                ME.controls(Token::CatToken, 3),
            ]),
    ];
}
