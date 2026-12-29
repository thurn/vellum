// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Good King Mog XII {4}{W}
//! Enchantment Creature — Saga Moogle, 4/4
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Create two 1/2 white Moogle creature tokens with lifelink.
//! II, III — Whenever you cast a noncreature spell this turn, create a token that's a copy of a
//! non-Saga token you control.
//! IV — Put two +1/+1 counters on each other Moogle you control.
//! Flying, lifelink
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Summon: Good King Mog XII
static MOOGLE: CardDef = Token::MoogleToken.keywords(Keywords::LIFELINK).card();

const NON_SAGA_TOKEN: Filter = Filter::All(&[
    Filter::Not(&Filter::Subtype(Subtype::Saga)),
    Filter::Whose(&Players::You),
    Filter::Token,
]);

pub static CARD: CardDef = Printed::SummonGoodKingMogXii
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &MOOGLE, 2)),
        Ability::chapters::<2, 3>().effect(&grant_trigger(3)),
        Ability::chapter(4).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Moogle),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            2,
        )),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()).until(Duration::EndOfTurn))
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents(NON_SAGA_TOKEN),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                create_copy(you(), those()),
            ])),
    ])
    .card()
    .creating(&[&MOOGLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOG: &str = Card::SummonGoodKingMogXii;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("chapter II copies a non-Saga token with hexproof without targeting it")
            .interaction(&[Card::PrivilegedPosition, Card::SolRing])
            .battlefield(P0, &[Card::PrivilegedPosition, Card::Plains, Card::Plains])
            .permanents(
                P0,
                &[
                    Permanent::new(MOG).counters(CounterKind::Lore, 1).sick(),
                    Permanent::token("Moogle Token").sick(),
                ],
            )
            .hand(P0, &[Card::SolRing])
            .library(P0, &[Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.casts(Card::SolRing),
                Resolve,
                Resolve,
                ME.controls("Moogle Token", 2),
            ]),
        Scenario::new("chapter II does nothing when you control no non-Saga token")
            .interaction(&[Card::SolRing])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .permanents(
                P0,
                &[Permanent::new(MOG).counters(CounterKind::Lore, 1).sick()],
            )
            .hand(P0, &[Card::SolRing])
            .library(P0, &[Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.casts(Card::SolRing),
                Resolve,
                Resolve,
                ME.controls(Card::SolRing, 1),
                ME.controls("Moogle Token", 0),
            ]),
    ];
}
