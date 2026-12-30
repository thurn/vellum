// Generated from the card store by `just card header`: notes go below the end marker.
//! Diplomatic Escort {1}{U}
//! Creature — Human Spellshaper, 1/1
//!
//! {U}, {T}, Discard a card: Counter target spell or ability that targets a creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiplomaticEscort
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::SpellOrAbility,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            }),
            only: false,
        },
    ))
    .effect(&counter(target()))])
    .card();
