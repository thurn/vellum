// Generated from the card store by `just card header`: notes go below the end marker.
//! Seafloor Stalker {2}{U}
//! Creature — Merfolk Rogue, 2/3
//!
//! {4}{U}: This creature gets +1/+0 until end of turn and can't be blocked this turn. This ability
//! costs {1} less to activate for each creature in your party. (Your party consists of up to one
//! each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread eaf863935d6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeafloorStalker
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}")))
        .costs_less_by(&Amount::Party(Players::You))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
