// Generated from the card store by `just card header`: notes go below the end marker.
//! Clan Crafter {1}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "{2}, Sacrifice an artifact: Put a +1/+1 counter on this
//! creature and draw a card."
// End of the generated card header.
// Provisional (unread 280484ae90b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClanCrafter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .grants(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .card();
