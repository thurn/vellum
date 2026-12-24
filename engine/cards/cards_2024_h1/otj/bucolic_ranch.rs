// Generated from the card store by `just card header`: notes go below the end marker.
//! Bucolic Ranch
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Mount spell.
//! {3}, {T}: Look at the top card of your library. If it's a Mount card, you may reveal it and put
//! it into your hand. If you don't put it into your hand, you may put it on the bottom of your
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MOUNT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Mount),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

static LOOK_FOR_A_MOUNT: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Subtype(Subtype::Mount)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    reveal(those()),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &may(
            you(),
            &put_into_library(top_of_library(&Players::You, 1), LibraryPosition::Bottom),
        ),
    ),
]);

pub static CARD: CardDef = Printed::BucolicRanch
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&MOUNT_SPELLS),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&LOOK_FOR_A_MOUNT),
    ])
    .card();
