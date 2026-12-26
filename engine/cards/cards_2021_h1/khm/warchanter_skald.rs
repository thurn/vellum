// Generated from the card store by `just card header`: notes go below the end marker.
//! Warchanter Skald {2}{W}
//! Creature — Dwarf Cleric, 2/3
//!
//! Whenever this creature becomes tapped, if it's enchanted or equipped, create a 2/1 red Dwarf
//! Berserker creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static DWARF_BERSERKER: CardDef = Token::DwarfBerserkerToken.card();

pub static CARD: CardDef = Printed::WarchanterSkald
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::BecomesTapped, Subject::This))
            .only_if(&Condition::Is(
                Objects::This,
                Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
            ))
            .effect(&create_tokens(you(), &DWARF_BERSERKER, 1)),
    ])
    .card()
    .creating(&[&DWARF_BERSERKER]);
