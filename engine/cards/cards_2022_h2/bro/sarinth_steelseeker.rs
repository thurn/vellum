// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarinth Steelseeker {1}{G}
//! Creature — Human Artificer Scout, 1/2
//!
//! Whenever an artifact you control enters, look at the top card of your library. If it's a land
//! card, you may reveal it and put it into your hand. If you don't put the card into your hand, you
//! may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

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

pub static CARD: CardDef = Printed::SarinthSteelseeker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&LOOK_THEN_TAKE_LAND)])
    .card();
