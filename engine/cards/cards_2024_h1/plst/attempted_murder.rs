// Generated from the card store by `just card header`: notes go below the end marker.
//! Attempted Murder {X}{B}{B}
//! Sorcery
//!
//! Choose target creature. Roll X six-sided dice. For each even result, put two -1/-1 counters on
//! that creature. For each odd result, create a 1/2 blue Bird creature token with flying named
//! Storm Crow.
// End of the generated card header.

use crate::prelude::*;

static STORM_CROW: CardDef = unprinted_token(
    "Storm Crow",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Bird]),
    Colors::BLUE,
    Some((1, 2)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::AttemptedMurder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature()))
        .effect(&Effect::roll_dice(
            &Amount::X,
            6,
            &[
                each_even(&[Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::MinusOne,
                    count: Amount::Times(2, &Amount::ThatMany),
                }]),
                each_odd(&[create_tokens_arriving(
                    you(),
                    &STORM_CROW,
                    Amount::ThatMany,
                    Arrival::NONE,
                )]),
            ],
        ))])
    .wordings(&[Wording::of(0)
        .says_target_first()
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&STORM_CROW]);
