// Generated from the card store by `just card header`: notes go below the end marker.
//! Winding Canyons
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: You may cast creature spells this turn as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES_HAVE_FLASH: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
    when: When::AsInstant,
};

pub static CARD: CardDef = Printed::WindingCanyons
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&change_rule(&CREATURES_HAVE_FLASH, Duration::EndOfTurn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
