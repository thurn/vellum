// Generated from the card store by `just card header`: notes go below the end marker.
//! Analyze the Pollen {G}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may collect evidence 8. (Exile cards with total
//! mana value 8 or greater from your graveyard.)
//! Search your library for a basic land card. If evidence was collected, instead search your
//! library for a creature or land card. Reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

const CREATURE_OR_LAND: Filter = Filter::Types(Types::CREATURE.union(Types::LAND));

pub static CARD: CardDef = Printed::AnalyzeThePollen
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Evidence),
        &search(you(), CREATURE_OR_LAND, Found::RevealToHand),
        &search(you(), BASIC_LAND, Found::RevealToHand),
    ))])
    .casting(&[CastingOption::Evidence(8)])
    .card();
