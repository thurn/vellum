// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinnacle Monk {3}{R}{R}
//! Creature — Djinn Monk, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, return target instant or sorcery card from your graveyard to your
//! hand.
//!
//! Mystic Peak
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PinnacleMonk,
    PrintedShape::PinnacleMonk,
    &[
        Printed::PinnacleMonk.abilities(&[
            Ability::prowess(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::graveyard_card(Filter::All(&[
                    instant_or_sorcery(),
                    yours(),
                ])))
                .effect(&return_to_hand(target())),
        ]),
        Printed::MysticPeak.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
