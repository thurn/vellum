// Generated from the card store by `just card header`: notes go below the end marker.
//! Hithlain Rope {2}
//! Artifact
//!
//! This artifact can't be sacrificed.
//! {1}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle. The player to your right gains control of this artifact.
//! {2}, {T}: Draw a card. The player to your right gains control of this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The player to your right gains control of this artifact."
const HANDED_ON: Effect = modify(
    this(),
    &[Modification::ControlBy(&Players::RightOfController)],
    Duration::Indefinite,
);

pub static CARD: CardDef = Printed::HithlainRope
    .abilities(&[
        Ability::rule_change(&CANT_BE_SACRIFICED),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            HANDED_ON,
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), HANDED_ON])),
    ])
    .card();
