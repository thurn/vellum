// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fifteenth Doctor {2}{U}{R}
//! Legendary Creature — Time Lord Doctor, 3/3
//!
//! Whenever The Fifteenth Doctor enters or attacks, mill three cards. You may put an artifact card
//! with mana value 2 or 3 from among them into your hand.
//! The first nonartifact spell you cast each turn has improvise. (Your artifacts can help cast that
//! spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// End of the generated card header.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

/// "An artifact card with mana value 2 or 3."
const SMALL_ARTIFACT: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::AnyOf(&[
        Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Number(2)),
        Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Number(3)),
    ]),
]);

pub static CARD: CardDef = Printed::TheFifteenthDoctor
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&sequence(&[
            mill(you(), 3),
            may_choose(
                you(),
                matching(&those(), SMALL_ARTIFACT),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::rule_change(&RuleChange::first_spell_pays_with(
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
            Keywords::IMPROVISE,
        )),
    ])
    .card();
