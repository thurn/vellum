// Generated from the card store by `just card header`: notes go below the end marker.
//! Hemlock Vial {1}{B}
//! Artifact
//!
//! When this artifact enters, you draw a card and you lose 1 life.
//! {B}, {T}, Sacrifice this artifact: Each equipped creature and Equipment you control gains
//! deathtouch until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each equipped creature and Equipment you control".
const EQUIPPED_AND_EQUIPMENT: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Equipped]),
        Filter::Subtype(Subtype::Equipment),
    ]),
    yours(),
]));

pub static CARD: CardDef = Printed::HemlockVial
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &modify(
                EQUIPPED_AND_EQUIPMENT,
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
