// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Tutelage {2}{U}
//! Enchantment
//!
//! Whenever you draw a card, target opponent mills two cards. If two nonland cards that share a
//! color were milled this way, repeat this process.
//! {5}{U}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_MILLED: Objects =
    Objects::Matching(&Objects::Milled, Filter::Not(&Filter::Types(Types::LAND)));

const REPEAT_CONDITION: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&NONLAND_MILLED),
        Comparison::Equal,
        Amount::Fixed(2),
    ),
    Condition::ShareColor(NONLAND_MILLED),
]);

static MILL_AND_REPEAT: Effect = Effect::Repeat {
    player: you(),
    body: &mill(target_player(), 2),
    stop: Stop::Unless(&REPEAT_CONDITION),
};

pub static CARD: CardDef = Printed::SphinxsTutelage
    .abilities(&[
        Ability::triggered(&Trigger::draws(you()))
            .target(&TargetSpec::opponent())
            .effect(&MILL_AND_REPEAT),
        Ability::activated(Cost::mana(mana("{5}{U}")))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
