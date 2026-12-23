// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveling Botanist {1}{G}
//! Creature — Dog Scout, 2/3
//!
//! Whenever this creature becomes tapped, look at the top card of your library. If it's a land
//! card, you may reveal it and put it into your hand. If you don't put the card into your hand, you
//! may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_THEN_TAKE_LAND: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), land()),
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

pub static CARD: CardDef = Printed::TravelingBotanist
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&LOOK_THEN_TAKE_LAND)])
    .card();
