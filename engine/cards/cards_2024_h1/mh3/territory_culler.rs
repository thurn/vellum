// Generated from the card store by `just card header`: notes go below the end marker.
//! Territory Culler {4}{G}
//! Creature — Eldrazi, 7/5
//!
//! Devoid (This card has no color.)
//! Reach
//! Landfall — Whenever a land you control enters, look at the top card of your library. If it's a
//! creature card, you may reveal it and put it into your hand. If you don't put the card into your
//! hand, you may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

static LOOK_THEN_TAKE_CREATURE: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), creature()),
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

pub static CARD: CardDef = Printed::TerritoryCuller
    .keywords(Keywords::DEVOID.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&LOOK_THEN_TAKE_CREATURE)])
    .card();
