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
    .card()
    .creating(&[&STORM_CROW]);
