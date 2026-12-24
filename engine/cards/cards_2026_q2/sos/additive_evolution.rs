// Generated from the card store by `just card header`: notes go below the end marker.
//! Additive Evolution {3}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 0/0 green and blue Fractal creature token. Put three
//! +1/+1 counters on it.
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It
//! gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 9595b83de6a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Additive Evolution
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::AdditiveEvolution
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            add_counters(those(), CounterKind::PlusOne, 3),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&FRACTAL]);
