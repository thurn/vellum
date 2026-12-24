// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Fell Rites {W}{B}
//! Creature — Human Warlock, 2/2
//!
//! {T}, Pay 3 life, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield. Activate only as a sorcery.
//! Unearth {3}{W}{B} ({3}{W}{B}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 7645aba7d13d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfFellRites
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Life(3),
            CostPart::SACRIFICE,
        ]))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target())),
        Ability::unearth(mana("{3}{W}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
