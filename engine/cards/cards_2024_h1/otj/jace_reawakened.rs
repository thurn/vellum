// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace Reawakened {U}{U}
//! Legendary Planeswalker — Jace, loyalty 3
//!
//! You can't cast Jace Reawakened during your first, second, or third turns of the game.
//! +1: Draw a card, then discard a card.
//! +1: You may exile a nonland card with mana value 3 or less from your hand. If you do, it becomes
//! plotted.
//! −6: Until end of turn, whenever you cast a spell, copy it. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_AND_PLOT: Effect = sequence(&[
    may_choose(
        you(),
        cards_in(
            Zone::Hand,
            &you(),
            Filter::All(&[nonland(), mana_value_at_most(3)]),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
    if_then(
        Condition::Did,
        &permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLOTTED),
    ),
]);

pub static CARD: CardDef = Printed::JaceReawakened
    .cast_only_if(&Condition::NOT_IN_YOUR_FIRST_THREE_TURNS)
    .abilities(&[
        Ability::loyalty(1).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::loyalty(1).effect(&EXILE_AND_PLOT),
        Ability::loyalty(-6).effect(&grant_trigger(3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).until(Duration::EndOfTurn))
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
