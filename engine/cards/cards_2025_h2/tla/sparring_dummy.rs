// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparring Dummy {1}{G}
//! Artifact Creature — Scarecrow, 1/3
//!
//! Defender
//! {T}: Mill a card. You may put a land card milled this way into your hand. You gain 2 life if a
//! Lesson card is milled this way. (To mill a card, put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_MILLED: Objects = Objects::Matching(&those(), Filter::Types(Types::LAND));

static TAKE_LAND: Effect = sequence(&[
    may_choose(
        you(),
        LANDS_MILLED,
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
]);

static TAKE_LAND_AND_GAIN: Effect = sequence(&[
    may_choose(
        you(),
        LANDS_MILLED,
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    gain_life(you(), 2),
]);

pub static CARD: CardDef = Printed::SparringDummy
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        mill(you(), 1),
        if_else(
            Condition::Is(
                Objects::Matching(&those(), Filter::Subtype(Subtype::Lesson)),
                Filter::Any,
            ),
            &TAKE_LAND_AND_GAIN,
            &TAKE_LAND,
        ),
    ]))])
    .card();
