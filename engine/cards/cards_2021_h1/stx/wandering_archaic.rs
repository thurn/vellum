// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Archaic {5}
//! Creature — Avatar, 4/4
//!
//! Whenever an opponent casts an instant or sorcery spell, they may pay {2}. If they don't, you may
//! copy that spell. You may choose new targets for the copy.
//!
//! Explore the Vastlands {3}
//! Sorcery
//!
//! Each player looks at the top five cards of their library and may reveal a land card and/or an
//! instant or sorcery card from among them. Each player puts the cards they revealed this way into
//! their hand and the rest on the bottom of their library in a random order. Each player gains 3
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_CARD: Choose = Choose {
    count: 1,
    up_to: true,
    filter: land(),
    to: PutTo::Hand { reveal: true },
    different: None,
};

const INSTANT_OR_SORCERY_CARD: Choose = Choose {
    count: 1,
    up_to: true,
    filter: instant_or_sorcery(),
    to: PutTo::Hand { reveal: true },
    different: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::WanderingArchaic,
    PrintedShape::WanderingArchaic,
    &[
        Printed::WanderingArchaic
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::EachOpponent,
                instant_or_sorcery(),
            ))
            .effect(&unless_pays(
                &may(you(), &copy_spell(Objects::TriggeredOn)),
                that_player(),
                mana("{2}"),
            ))]),
        Printed::ExploreTheVastlands
            .abilities(&[Ability::spell().effect(&sequence(&[
                Effect::Dig {
                    player: each_player(),
                    library: None,
                    look: Amount::Fixed(5),
                    take: Taken::ChooseThenRevealed(&LAND_CARD, &INSTANT_OR_SORCERY_CARD),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                },
                gain_life(each_player(), 3),
            ]))]),
    ],
);
