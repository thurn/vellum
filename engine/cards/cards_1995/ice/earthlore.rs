// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthlore {G}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Tap enchanted land: Target blocking creature gets +1/+2 until end of turn. Activate only if
//! enchanted land is untapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthlore
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::activated(Cost::part(&CostPart::tap_n(
            Filter::OneOf(&Objects::AttachedTo),
            1,
        )))
        .only_if(&Condition::Is(Objects::AttachedTo, untapped()))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
