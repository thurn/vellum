// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanna, Ship's Navigator {1}{W}{U}
//! Legendary Creature — Human Artificer, 1/2
//!
//! {1}{W}{U}, {T}: Return target artifact or enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d9abda5e1a0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HannaShipsNavigator
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
