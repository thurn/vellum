// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsessive Pursuit {1}{B}
//! Enchantment
//!
//! When this enchantment enters and at the beginning of your upkeep, you lose 1 life and create a
//! Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you attack, put X +1/+1 counters on target attacking creature, where X is the number of
//! permanents you've sacrificed this turn. If X is three or more, that creature gains lifelink
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const SACRIFICED: Amount = Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn);

static LOSE_LIFE_AND_CREATE_CLUE: Effect =
    sequence(&[lose_life(you(), 1), create_tokens(you(), &CLUE, 1)]);

pub static CARD: CardDef = Printed::ObsessivePursuit
    .abilities(&[
        when_enters(&LOSE_LIFE_AND_CREATE_CLUE),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&LOSE_LIFE_AND_CREATE_CLUE)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: SACRIFICED,
                },
                if_then(
                    Condition::Compare(SACRIFICED, Comparison::AtLeast, Amount::Fixed(3)),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::LIFELINK)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[&CLUE]);
