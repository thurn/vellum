// Generated from the card store by `just card header`: notes go below the end marker.
//! Broken Visage {4}{B}
//! Instant
//!
//! Destroy target nonartifact attacking creature. It can't be regenerated. Create a black Spirit
//! creature token. Its power is equal to that creature's power and its toughness is equal to that
//! creature's toughness. Sacrifice the token at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = unprinted_token(
    "Spirit Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Spirit]),
    Colors::BLACK,
    Some((0, 0)),
)
.card();

pub static CARD: CardDef = Printed::BrokenVisage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                destroy_without_regeneration(target()),
                Effect::Bring(Bring::TokenWithStats {
                    token: &SPIRIT,
                    from: target(),
                }),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&SPIRIT]);
