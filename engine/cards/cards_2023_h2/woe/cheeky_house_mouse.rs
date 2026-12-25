// Generated from the card store by `just card header`: notes go below the end marker.
//! Cheeky House-Mouse {W}
//! Creature — Mouse, 2/1
//!
//! Squeak By {W}
//! Sorcery — Adventure
//!
//! Target creature you control gets +1/+1 until end of turn. It can't be blocked by creatures with
//! power 3 or greater this turn.
// End of the generated card header.
// Provisional (unread 2d87fe46dc52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CheekyHouseMouse,
    PrintedShape::CheekyHouseMouse,
    &[
        Printed::CheekyHouseMouse,
        Printed::SqueakBy.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &blocked_by(target(), BlockedBy::Matching(&power_at_least(3))),
                    Duration::EndOfTurn,
                ),
            ]))]),
    ],
);
