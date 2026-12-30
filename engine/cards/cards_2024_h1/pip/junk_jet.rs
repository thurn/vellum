// Generated from the card store by `just card header`: notes go below the end marker.
//! Junk Jet {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a Junk token. (It's an artifact with "{T}, Sacrifice this
//! token: Exile the top card of your library. You may play that card this turn. Activate only as a
//! sorcery.")
//! {3}, Sacrifice another artifact: Double equipped creature's power until end of turn.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::JunkJet
    .abilities(&[
        when_enters(&create_tokens(you(), &JUNK, 1)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&modify(
            Objects::AttachedTo,
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: false,
            }],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[&JUNK]);
