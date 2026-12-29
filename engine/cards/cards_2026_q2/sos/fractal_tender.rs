// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractal Tender {3}{G}{U}
//! Creature — Elf Wizard, 3/3
//!
//! Ward {2}
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! At the beginning of each end step, if you put a counter on this creature this turn, create a 0/0
//! green and blue Fractal creature token and put three +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Fractal Tender
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::FractalTender
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::increment(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Is(this(), Filter::PutCounterOnThisTurn))
            .effect(&sequence(&[
                create_tokens(you(), &FRACTAL, 1),
                add_counters(those(), CounterKind::PlusOne, 3),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TENDER: &str = "Fractal Tender";
    const HEXMAGE: &str = "Vampire Hexmage";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fractal Tender remembers a counter removed before the end step")
                .interaction(&[HEXMAGE, "Hill Giant"])
                .battlefield(
                    P0,
                    &[
                        TENDER,
                        HEXMAGE,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &["Hill Giant"])
                .actions(&[
                    ME.casts("Hill Giant"),
                    stack(2),
                    Resolve,
                    ME.counters(TENDER, CounterKind::PlusOne, 1),
                    Resolve,
                    ME.activates(HEXMAGE, 0),
                    ME.targets(TENDER),
                    Resolve,
                    ME.counters(TENDER, CounterKind::PlusOne, 0),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls("Fractal Token", 1),
                ]),
        ];
}
