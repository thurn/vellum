// Generated from the card store by `just card header`: notes go below the end marker.
//! Growing Rites of Itlimoc {2}{G}
//! Legendary Enchantment
//!
//! When Growing Rites of Itlimoc enters, look at the top four cards of your library. You may reveal
//! a creature card from among them and put it into your hand. Put the rest on the bottom of your
//! library in any order.
//! At the beginning of your end step, if you control four or more creatures, transform Growing
//! Rites of Itlimoc.
//!
//! Itlimoc, Cradle of the Sun
//! Legendary Land
//!
//! (Transforms from Growing Rites of Itlimoc.)
//! {T}: Add {G}.
//! {T}: Add {G} for each creature you control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GrowingRitesOfItlimoc,
    PrintedShape::GrowingRitesOfItlimoc,
    &[
        Printed::GrowingRitesOfItlimoc.abilities(&[
            when_enters(&dig(
                you(),
                4,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
                LibraryOrder::Any,
            )),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ))
                .effect(&transform(this())),
        ]),
        Printed::ItlimocCradleOfTheSun.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::mana_of(
                Cost::TAP,
                &[Term::counted(
                    ManaColor::Green,
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
            ),
        ]),
    ],
);
