// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghen, Arcanum Weaver {R}{W}{B}
//! Legendary Creature — Human Wizard, 2/3
//!
//! {R}{W}{B}, {T}, Sacrifice an enchantment: Return target enchantment card from your graveyard to
//! the battlefield.
// End of the generated card header.
// Phase draft 1863fb29ee35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhenArcanumWeaver
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}{W}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT)),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Whose(&Players::You),
        ]),
    ))
    .effect(&return_to_battlefield(target()))])
    .card();
