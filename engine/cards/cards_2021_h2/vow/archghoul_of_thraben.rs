// Generated from the card store by `just card header`: notes go below the end marker.
//! Archghoul of Thraben {2}{B}
//! Creature — Zombie Cleric, 3/2
//!
//! Whenever this creature or another Zombie you control dies, look at the top card of your library.
//! If it's a Zombie card, you may reveal it and put it into your hand. If you don't put the card
//! into your hand, you may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIE_OF_YOURS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    Filter::Whose(&Players::You),
]);

static LOOK: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Subtype(Subtype::Zombie)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    reveal(those()),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &may(you(), &put_into_graveyard(top_of_library(&Players::You, 1))),
    ),
]);

pub static CARD: CardDef = Printed::ArchghoulOfThraben
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(ZOMBIE_OF_YOURS),
            )
        },
    )
    .effect(&LOOK)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
