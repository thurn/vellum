// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellion Crucible
//! Land
//!
//! {T}: Add {C}.
//! {1}{R}, {T}: Put a pressure counter on this land.
//! {1}{R}, {T}, Remove two pressure counters from this land and sacrifice it: Create a 4/4 red
//! Hellion creature token with haste. (It can attack and {T} as soon as it comes under your
//! control.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hellion Crucible
static HELLION: CardDef = Token::HellionToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::HellionCrucible
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Pressure,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[
                CostPart::TAP,
                CostPart::remove_n(CounterKind::Pressure, 2),
                CostPart::SACRIFICE,
            ],
        ))
        .effect(&create_tokens(you(), &HELLION, 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&HELLION]);
