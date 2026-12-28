// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin, Company's Leader {4}{R}
//! Legendary Creature — Dwarf Warrior, 4/5
//!
//! Whenever a Dwarf you control deals combat damage to a player or battle, create two Treasure
//! tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
//! {10}: Creatures you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo};

pub static CARD: CardDef = Printed::ThorinCompanysLeader
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dwarf), yours()])),
            Dealing::Combat,
            DealtTo::PlayerOrBattle,
        ))
        .effect(&create_tokens(you(), &TREASURE, 2)),
        Ability::activated(Cost::mana(mana("{10}"))).effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
