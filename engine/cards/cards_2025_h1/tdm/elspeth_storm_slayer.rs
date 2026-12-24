// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth, Storm Slayer {3}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 5
//!
//! If one or more tokens would be created under your control, twice that many of those tokens are
//! created instead.
//! +1: Create a 1/1 white Soldier creature token.
//! 0: Put a +1/+1 counter on each creature you control. Those creatures gain flying until your next
//! turn.
//! −3: Destroy target creature an opponent controls with mana value 3 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Elspeth, Storm Slayer
static SOLDIER: CardDef = Token::SoldierTokenW11.card();

pub static CARD: CardDef = Printed::ElspethStormSlayer
    .abilities(&[
        Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        )),
        Ability::loyalty(1).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::loyalty(0).effect(&sequence(&[
            add_counters(
                permanents(creature_you_control()),
                CounterKind::PlusOne,
                1,
            ),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::UntilYourNextTurn,
            ),
        ])),
        Ability::loyalty(-3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_least(3),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&SOLDIER]);
