// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrowgoyf {2}{B}
//! Creature — Lhurgoyf, */1+*
//!
//! Deathtouch, lifelink
//! Barrowgoyf's power is equal to the number of card types among cards in all graveyards and its
//! toughness is equal to that number plus 1.
//! Whenever this creature deals combat damage to a player, you may mill that many cards. If you do,
//! you may put a creature card from among them into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Barrowgoyf
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &Effect::Mill {
                    player: you(),
                    count: Amount::Carried,
                },
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    may_choose(
                        you(),
                        Objects::Matching(&those(), creature()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ),
        ])),
    ])
    .card();
