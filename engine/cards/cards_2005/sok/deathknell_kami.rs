// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathknell Kami {1}{B}
//! Creature — Spirit, 0/1
//!
//! Flying
//! {2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end
//! step.
//! Soulshift 1 (When this creature dies, you may return target Spirit card with mana value 1 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 07f8dc1de959, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathknellKami
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            delay_with(2, this()),
        ])),
        Ability::soulshift(1),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
