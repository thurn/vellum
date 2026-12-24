// Generated from the card store by `just card header`: notes go below the end marker.
//! Ozolith, the Shattered Spire {1}{G}
//! Legendary Artifact
//!
//! If one or more +1/+1 counters would be put on an artifact or creature you control, that many
//! plus one +1/+1 counters are put on it instead.
//! {1}{G}, {T}: Put a +1/+1 counter on target artifact or creature you control. Activate only as a
//! sorcery.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7f3d4585f291, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OzolithTheShatteredSpire
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
