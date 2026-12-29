// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone, Mystery Unraveler {2}{G}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Landfall — Whenever a land you control enters, manifest dread if this is the first time this
//! ability has resolved this turn. Otherwise, you may turn a permanent you control face up. (To
//! manifest dread, look at the top two cards of your library. Put one onto the battlefield face
//! down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana
//! cost if it's a creature card.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);
const YOUR_FACE_DOWN: Objects = permanents(Filter::All(&[yours(), Filter::FaceDown]));

pub static CARD: CardDef = Printed::ZimoneMysteryUnraveler
    .abilities(&[Ability::triggered(&LANDFALL).landfall().effect(&if_else(
        Condition::Compare(
            Amount::TimesResolvedThisTurn,
            Comparison::Equal,
            Amount::Fixed(1),
        ),
        &manifest_dread(you()),
        &sequence(&[
            may_choose(you(), YOUR_FACE_DOWN, Prompt::new(Purpose::Choose).most(1)),
            turn_face_up(those()),
        ]),
    ))])
    .card();
