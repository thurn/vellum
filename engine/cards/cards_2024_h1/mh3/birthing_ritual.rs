// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthing Ritual {1}{G}
//! Enchantment
//!
//! At the beginning of your end step, if you control a creature, look at the top seven cards of
//! your library. Then you may sacrifice a creature. If you do, you may put a creature card with
//! mana value X or less from among those cards onto the battlefield, where X is 1 plus the
//! sacrificed creature's mana value. Put the rest on the bottom of your library in a random order.
// End of the generated card header.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(creature_you_control());

/// "1 plus the sacrificed creature's mana value".
static X: Amount = Amount::Plus(1, &Amount::ManaValue(Objects::Sacrificed));

/// "You may put a creature card with mana value X or less from among those cards onto the
/// battlefield".
static PUT_A_CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Amount(&X)),
    ]),
    to: PutTo::Battlefield { tapped: false },
};

pub static CARD: CardDef = Printed::BirthingRitual
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&YOUR_CREATURES),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                look_at(you(), top_of_library(&Players::You, 7)),
                may(you(), &sacrifice_chosen(you(), creature(), 1)),
                if_else(
                    if_you_do(),
                    &dig_choose(
                        you(),
                        7,
                        &PUT_A_CREATURE,
                        LibraryRest::Bottom(LibraryOrder::Random),
                    ),
                    &dig(you(), 7, Taken::None, LibraryOrder::Random),
                ),
            ])),
    ])
    .card();
