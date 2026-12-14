// Generated from the card store by `just card header`: notes go below the end marker.
//! Field of the Dead
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! Whenever this land or another land you control enters, if you control seven or more lands with
//! different names, create a 2/2 black Zombie creature token.
// End of the generated card header.

use crate::prelude::*;

/// The 2/2 black Zombie creature token.
pub static ZOMBIE: CardDef = Token::ZombieToken.card();

const LAND_YOU_CONTROL: Filter = Filter::All(&[land(), yours()]);
const LANDS_YOU_CONTROL: Objects = permanents(LAND_YOU_CONTROL);

/// "Whenever this land or another land you control enters"
static ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(LAND_YOU_CONTROL),
);

/// "If you control seven or more lands with different names"
static SEVEN_NAMES: Condition = Condition::Compare(
    Amount::Distinct(Quality::Name, &LANDS_YOU_CONTROL),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::FieldOfTheDead
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&ENTERS)
            .only_if(&SEVEN_NAMES)
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
