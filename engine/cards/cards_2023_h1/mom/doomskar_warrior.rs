// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar Warrior {2}{G}{G}
//! Creature — Human Warrior, 4/3
//!
//! Backup 1
//! Trample
//! Whenever this creature deals combat damage to a player or battle, look at that many cards from
//! the top of your library. You may reveal a creature or land card from among them and put it into
//! your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Printed below backup, so backup grants it ([`backup_effects`]'s grants index `Face::grants`).
const DIGS: Ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
    .effect(&dig_looking(
        you(),
        carried(),
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[creature(), land()]))),
        LibraryRest::Bottom(LibraryOrder::Random),
    ));

pub static CARD: CardDef = Printed::DoomskarWarrior
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        backup(&sequence(&backup_effects(
            1,
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        ))),
        DIGS,
    ])
    .grants(&[DIGS])
    .card();
