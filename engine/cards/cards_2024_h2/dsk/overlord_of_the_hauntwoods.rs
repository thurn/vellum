// Generated from the card store by `just card header`: notes go below the end marker.
//! Overlord of the Hauntwoods {3}{G}{G}
//! Enchantment Creature — Avatar Horror, 6/5
//!
//! Impending 4—{1}{G}{G} (If you cast this spell for its impending cost, it enters with four time
//! counters and isn't a creature until the last is removed. At the beginning of your end step,
//! remove a time counter from it.)
//! Whenever this permanent enters or attacks, create a tapped colorless land token named Everywhere
//! that is every basic land type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Overlord of the Hauntwoods
/// The token is every basic land type by an ability of its own: its printed type line in the
/// card store has no subtypes.
static EVERY_BASIC_LAND_TYPE: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::AddEveryBasicLandType],
};

static EVERYWHERE: CardDef = Token::Everywhere
    .abilities(&[Ability::static_ability(&EVERY_BASIC_LAND_TYPE)])
    .card();

const EFFECT: Effect =
    create_tokens_arriving(you(), &EVERYWHERE, Amount::Fixed(1), Arrival::TAPPED);

pub static CARD: CardDef = Printed::OverlordOfTheHauntwoods
    .abilities(&[
        Ability::impending(),
        Ability::impending_countdown(),
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS)).effect(&EFFECT),
    ])
    .casting(&[CastingOption::Impending {
        cost: mana("{1}{G}{G}"),
        counters: 4,
    }])
    .card()
    .creating(&[&EVERYWHERE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
