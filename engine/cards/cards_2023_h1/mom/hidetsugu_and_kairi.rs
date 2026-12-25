// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidetsugu and Kairi {2}{U}{U}{B}
//! Legendary Creature — Ogre Demon Dragon, 5/4
//!
//! Flying
//! When Hidetsugu and Kairi enters, draw three cards, then put two cards from your hand on top of
//! your library in any order.
//! When Hidetsugu and Kairi dies, exile the top card of your library. Target opponent loses life
//! equal to its mana value. If it's an instant or sorcery card, you may cast it without paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HidetsuguAndKairi
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), put_back(you(), 2)])),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::ManaValue(those()),
                },
                if_then(
                    Condition::Is(
                        those(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::INSTANT),
                            Filter::Types(Types::SORCERY),
                        ]),
                    ),
                    &may_cast_free(you(), those()),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
