// Generated from the card store by `just card header`: notes go below the end marker.
//! Repair and Recharge {3}{W}{W}
//! Sorcery
//!
//! Return target artifact, enchantment, or planeswalker card from your graveyard to the
//! battlefield. Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana
//! can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 19d2c4018e28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::RepairAndRecharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ]))])
    .card()
    .creating(&[&POWERSTONE]);
