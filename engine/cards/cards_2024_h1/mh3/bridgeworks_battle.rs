// Generated from the card store by `just card header`: notes go below the end marker.
//! Bridgeworks Battle {2}{G}
//! Sorcery
//!
//! Target creature you control gets +2/+2 until end of turn. It fights up to one target creature
//! you don't control. (Each deals damage equal to its power to the other.)
//!
//! Tanglespan Bridgeworks
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BridgeworksBattle,
    PrintedShape::BridgeworksBattle,
    &[
        Printed::BridgeworksBattle.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), Filter::Not(&yours())]),
                ),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                fight(target(), nth_target(1)),
            ]))]),
        Printed::TanglespanBridgeworks.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
