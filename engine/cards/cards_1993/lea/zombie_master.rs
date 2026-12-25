// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Master {1}{B}{B}
//! Creature — Zombie, 2/3
//!
//! Other Zombie creatures have swampwalk. (They can't be blocked as long as defending player
//! controls a Swamp.)
//! Other Zombies have "{B}: Regenerate this permanent."
// End of the generated card header.
// Provisional (unread 62edc590db65, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieMaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SWAMPWALK)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::Subtype(Subtype::Zombie))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
