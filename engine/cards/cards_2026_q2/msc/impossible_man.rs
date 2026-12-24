// Generated from the card store by `just card header`: notes go below the end marker.
//! Impossible Man {2}{U}
//! Legendary Creature — Alien Shapeshifter, 1/4
//!
//! Flying
//! {2}{U}: Impossible Man becomes a copy of another target permanent until end of turn, except his
//! name is Impossible Man.
// End of the generated card header.
// Provisional (unread 585b7468a622, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpossibleMan
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::BecomeCopy {
            objects: this(),
            of: target(),
            except: Some(ExceptIx::new(0)),
            duration: Duration::EndOfTurn,
        })])
    .excepts(&[CopyException(&[CopyChange::Name("Impossible Man")])])
    .card();
