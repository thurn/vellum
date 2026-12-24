// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of Weaving {4}{U}{U}
//! Sorcery
//!
//! Choose up to five {P} worth of modes. You may choose the same mode more than once.
//! {P} — Draw a card.
//! {P}{P} — Choose an artifact or creature you control. Create a token that's a copy of it.
//! {P}{P}{P} — Return each nonland, nontoken permanent to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose(
    ModeCount::pawprints(5),
    &[
        Mode::new(&draw(you(), 1), &[]).pawprints(1),
        Mode::new(
            &sequence(&[
                choose(
                    you(),
                    permanents_controlled_by(
                        &you(),
                        Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), creature()]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                create_copy(you(), those()),
            ]),
            &[],
        )
        .pawprints(2),
        Mode::new(
            &return_to_hand(permanents(Filter::All(&[nonland(), nontoken()]))),
            &[],
        )
        .pawprints(3),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::SeasonOfWeaving
    .abilities(&[Ability::modal(&MODAL)])
    .card();
