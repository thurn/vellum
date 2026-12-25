// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Mustard {3}{R}{W}
//! Legendary Creature — Human Soldier, 5/5
//!
//! Vigilance
//! Other Soldiers you control have vigilance, trample, and haste.
//! {2}{R}{W}: Until end of turn, Soldiers you control gain "Whenever this creature attacks, it
//! deals 1 damage to defending player."
// End of the generated card header.
// Provisional (unread d273dbd5fdb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderMustard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Soldier),
            ]))),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{R}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Soldier),
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[whenever_attacks(&deal_damage_to(defending_player(), 1))])
    .card();
