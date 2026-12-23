// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudflat Village
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {B}. Spend this mana only to cast a creature spell.
//! {1}{B}, {T}, Sacrifice this land: Return target Bat, Lizard, Rat, or Squirrel card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::MudflatVillage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Bat),
                Filter::Subtype(Subtype::Lizard),
                Filter::Subtype(Subtype::Rat),
                Filter::Subtype(Subtype::Squirrel),
            ]),
            yours(),
        ])))
        .effect(&return_to_hand(target())),
    ])
    .card();
