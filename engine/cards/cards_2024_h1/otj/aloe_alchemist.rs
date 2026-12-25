// Generated from the card store by `just card header`: notes go below the end marker.
//! Aloe Alchemist {1}{G}
//! Creature — Plant Warlock, 3/2
//!
//! Trample
//! When this card becomes plotted, target creature gets +3/+2 and gains trample until end of turn.
//! Plot {1}{G} (You may pay {1}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AloeAlchemist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_PLOTTED)
            .in_zones(ZoneSet::of(Zone::Exile))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::plot(mana("{1}{G}")),
    ])
    .card();
