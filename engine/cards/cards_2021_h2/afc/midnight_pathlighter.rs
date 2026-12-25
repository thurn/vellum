// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Pathlighter {2}{W}{U}
//! Creature — Human Wizard, 2/3
//!
//! Creatures you control can't be blocked except by legendary creatures.
//! Whenever one or more creatures you control deal combat damage to a player, venture into the
//! dungeon. (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 22e9ed0c4a24, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::MidnightPathlighter
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            BlockedBy::OnlyMatching(&Filter::Supertypes(Supertypes::LEGENDARY)),
        )),
        Ability::triggered(&TRIGGER_0).effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
