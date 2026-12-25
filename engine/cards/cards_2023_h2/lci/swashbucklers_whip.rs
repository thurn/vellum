// Generated from the card store by `just card header`: notes go below the end marker.
//! Swashbuckler's Whip {1}
//! Artifact — Equipment
//!
//! Equipped creature has reach, "{2}, {T}: Tap target artifact or creature," and "{8}, {T}:
//! Discover 10." (Exile cards from the top of your library until you exile a nonland card with mana
//! value 10 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on
//! the bottom in a random order.)
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(10));

pub static CARD: CardDef = Printed::SwashbucklersWhip
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::REACH),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&DISCOVER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
