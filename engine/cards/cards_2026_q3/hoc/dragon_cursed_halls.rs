// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon-Cursed Halls
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Until end of turn, target creature gains "Whenever this creature deals combat damage
//! to a player, create a Treasure token."
// End of the generated card header.
// Provisional (unread b8588a33fb53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DragonCursedHalls
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
