// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Embereth {2}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, create a 3/1 red Knight creature token. Then if you're the
//! monarch, this enchantment deals X damage to each opponent, where X is the number of creatures
//! you control.
// End of the generated card header.
// Provisional (unread decf8c86b2bf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static KNIGHT: CardDef = unprinted_token(
    "Knight Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Knight]),
    Colors::RED,
    Some((3, 1)),
)
.card();

pub static CARD: CardDef = Printed::CourtOfEmbereth
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &KNIGHT, 1),
                if_then(
                    Condition::Holds(Players::You, PlayerDesignation::Monarch),
                    &Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                    },
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &KNIGHT]);
