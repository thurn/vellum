// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventory Management {R}{W}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! For each Aura and Equipment you control, you may attach it to a creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Aura and Equipment you control".
const YOURS: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::InventoryManagement
    .abilities(&[
        Ability::split_second(),
        Ability::spell().effect(&for_each_object(
            permanents(YOURS),
            &sequence(&[
                may_choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::AttachTo).most(1),
                ),
                attach(Objects::Each, those()),
            ]),
        )),
    ])
    .card();
