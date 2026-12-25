// Generated from the card store by `just card header`: notes go below the end marker.
//! Archpriest of Shadows {3}{B}{B}
//! Creature — Human Warlock, 4/4
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following abilities until end of turn.)
//! Deathtouch
//! Whenever this creature deals combat damage to a player or battle, return target creature card
//! from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Printed below backup, so backup grants it ([`backup_effects`]'s grants index `Face::grants`).
const REANIMATES: Ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        creature(),
        yours(),
    ])))
    .effect(&return_to_battlefield(target()));

pub static CARD: CardDef = Printed::ArchpriestOfShadows
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        backup(&sequence(&backup_effects(
            1,
            &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::grant(0),
            ],
        ))),
        REANIMATES,
    ])
    .grants(&[REANIMATES])
    .card();
