// Generated from the card store by `just card header`: notes go below the end marker.
//! Eden, Seat of the Sanctum
//! Land — Town
//!
//! {T}: Add {C}.
//! {5}, {T}: Mill two cards. Then you may sacrifice this land. When you do, return another target
//! permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdenSeatOfTheSanctum
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&sequence(&[
            mill(you(), 2),
            may(you(), &sacrifice(this())),
            reflexive(if_you_do(), 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    yours(),
                ]))
                .other(),
            )
            .effect(&return_to_hand(target())),
    ])
    .card();
