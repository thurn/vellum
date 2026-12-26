// Generated from the card store by `just card header`: notes go below the end marker.
//! The Biblioplex
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Look at the top card of your library. If it's an instant or sorcery card, you may
//! reveal it and put it into your hand. If you don't put the card into your hand, you may put it
//! into your graveyard. Activate only if you have exactly zero or seven cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND_ZERO_OR_SEVEN: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Count(&hand_of(&Players::You)),
        Comparison::Equal,
        Amount::Fixed(0),
    ),
    Condition::Compare(
        Amount::Count(&hand_of(&Players::You)),
        Comparison::Equal,
        Amount::Fixed(7),
    ),
]);

pub static CARD: CardDef = Printed::TheBiblioplex
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&HAND_ZERO_OR_SEVEN)
            .effect(&sequence(&[
                look_at(you(), top_of_library(&Players::You, 1)),
                may_choose(
                    you(),
                    Objects::Matching(&those(), instant_or_sorcery()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                reveal(those()),
                return_to_hand(those()),
                if_then(
                    Condition::Not(&Condition::Did),
                    &may(you(), &put_into_graveyard(top_of_library(&Players::You, 1))),
                ),
            ])),
    ])
    .card();
