// Generated from the card store by `just card header`: notes go below the end marker.
//! Burakos, Party Leader {3}{B}
//! Legendary Creature — Orc, 2/4
//!
//! Burakos is also a Cleric, Rogue, Warrior, and Wizard.
//! Whenever Burakos attacks, defending player loses X life and you create X Treasure tokens, where
//! X is the number of creatures in your party.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BurakosPartyLeader
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Cleric),
                Modification::AddSubtype(Subtype::Rogue),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        })
        .everywhere(),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: defending_player(),
                    amount: Amount::Party(Players::You),
                },
                create_tokens_arriving(
                    you(),
                    &TREASURE,
                    Amount::Party(Players::You),
                    Arrival::NONE,
                ),
            ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
