// Generated from the card store by `just card header`: notes go below the end marker.
//! Priority Boarding {2}{R}
//! Enchantment
//!
//! Whenever you roll a die, you may reveal the top card of your library. Do this only once each
//! turn. Whenever you reveal a card with mana value less than the result this way, you may exile
//! it. If you do, you may play it this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card with mana value less than the result": the result is the one the ability triggered on.
const LESS_THAN_THE_RESULT: Condition = Condition::Compare(
    Amount::ManaValue(those()),
    Comparison::LessThan,
    Amount::DieResult,
);

pub static CARD: CardDef = Printed::PriorityBoarding
    .abilities(&[
        Ability::triggered(&Trigger::rolls_die(Players::You))
            .effect(&sequence(&[
                may(you(), &reveal(top_of_library(&Players::You, 1))),
                if_then(
                    if_you_do(),
                    &reflexive_carrying_objects(LESS_THAN_THE_RESULT, 1, &those()),
                ),
            ]))
            .do_only_once_each_turn(),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            may(you(), &exile(Objects::Carried)),
            if_then(
                if_you_do(),
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::It)])])
    .card();
