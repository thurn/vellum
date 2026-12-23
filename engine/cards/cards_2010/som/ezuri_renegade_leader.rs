// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri, Renegade Leader {1}{G}{G}
//! Legendary Creature — Elf Warrior, 2/2
//!
//! {G}: Regenerate another target Elf.
//! {2}{G}{G}{G}: Elf creatures you control get +3/+3 and gain trample until end of turn.
// End of the generated card header.
// Phase draft 22dabae2b73a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzuriRenegadeLeader
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Elf)).other())
            .effect(&regenerate(target())),
        Ability::activated(Cost::mana(mana("{2}{G}{G}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ])),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
