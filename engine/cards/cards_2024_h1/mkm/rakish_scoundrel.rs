// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakish Scoundrel {2}{B}{G}
//! Creature — Elf Rogue, 3/3
//!
//! Deathtouch
//! When this creature enters or is turned face up, target creature gains indestructible until end
//! of turn.
//! Disguise {4}{B/G}{B/G} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_TURNS_UP: Trigger = Trigger::ENTERS.also(&Trigger::TURNED_FACE_UP);

pub static CARD: CardDef = Printed::RakishScoundrel
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&ENTERS_OR_TURNS_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{B/G}{B/G}")))])
    .card();
