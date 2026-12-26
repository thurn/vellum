// Generated from the card store by `just card header`: notes go below the end marker.
//! Cromat {W}{U}{B}{R}{G}
//! Legendary Creature — Illusion, 5/5
//!
//! {W}{B}: Destroy target creature blocking or blocked by Cromat.
//! {U}{R}: Cromat gains flying until end of turn.
//! {B}{G}: Regenerate Cromat.
//! {R}{W}: Cromat gets +1/+1 until end of turn.
//! {G}{U}: Put Cromat on top of its owner's library.
// End of the generated card header.
// Provisional (unread 080ff6c8d213, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cromat
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Either, &this()),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{U}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{R}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}{U}")))
            .effect(&put_into_library(this(), LibraryPosition::Top)),
    ])
    .wordings(&[Wording::of(4).refers(&[(1, Reference::It)])])
    .card();
