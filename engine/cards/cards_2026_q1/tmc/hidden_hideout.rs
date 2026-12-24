// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Hideout
//! Land
//!
//! This land enters tapped.
//! {T}: Add one mana of any color in your commander's color identity.
//! {2}, {T}: Target creature you control with a counter on it gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread d31e3497f525, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenHideout
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)]),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_any_counter(),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
