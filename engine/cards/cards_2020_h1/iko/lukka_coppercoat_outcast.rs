// Generated from the card store by `just card header`: notes go below the end marker.
//! Lukka, Coppercoat Outcast {3}{R}{R}
//! Legendary Planeswalker — Lukka, loyalty 5
//!
//! +1: Exile the top three cards of your library. Creature cards exiled this way gain "You may cast
//! this card from exile as long as you control a Lukka planeswalker."
//! −2: Exile target creature you control, then reveal cards from the top of your library until you
//! reveal a creature card with greater mana value. Put that card onto the battlefield and the rest
//! on the bottom of your library in a random order.
//! −7: Each creature you control deals damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LUKKA_PLANESWALKER: Filter = Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Subtype(Subtype::Lukka),
    Filter::Whose(&Players::You),
]);

const YOU_CONTROL_A_LUKKA: Condition = Condition::Compare(
    Amount::Count(&permanents(LUKKA_PLANESWALKER)),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

const GREATER_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::MoreThan,
        StatValue::Amount(&Amount::ManaValue(target())),
    ),
]);

const YOUR_CREATURES: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::LukkaCoppercoatOutcast
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                matching(&those(), creature()),
                Duration::Indefinite,
                CastTerms::PLAIN.only_if(&YOU_CONTROL_A_LUKKA),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&sequence(&[
                exile(target()),
                reveal_until_then(
                    you(),
                    GREATER_CREATURE,
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&damage_from(
            YOUR_CREATURES,
            &Recipients::Players(each_opponent()),
            Amount::Power(YOUR_CREATURES),
        )),
    ])
    .card();
