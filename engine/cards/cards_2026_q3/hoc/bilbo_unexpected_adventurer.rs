// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Unexpected Adventurer {3}{W}
//! Legendary Creature — Halfling Rogue, 2/2
//!
//! Bilbo can't be blocked by creatures with power 3 or greater.
//! Whenever Bilbo deals combat damage to a player or battle, put up to one target nonland permanent
//! card with mana value 3 or less from a graveyard onto the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: PutOnto = onto_battlefield(target());

pub static CARD: CardDef = Printed::BilboUnexpectedAdventurer
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&put_onto_battlefield(&RETURNED)),
    ])
    .card();
