// Generated from the card store by `just card header`: notes go below the end marker.
//! Raised by Wolves {3}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, create two 2/2 green Wolf creature tokens.
//! Enchanted creature gets +1/+1 for each Wolf you control.
// End of the generated card header.
// Phase draft 8a5d283bb061: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Raised by Wolves
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::RaisedByWolves
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&create_tokens(you(), &WOLF, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card()
    .creating(&[&WOLF]);
