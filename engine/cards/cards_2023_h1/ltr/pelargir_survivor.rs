// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelargir Survivor {1}{U}
//! Creature — Human Peasant, 1/3
//!
//! {T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.
//! {5}{U}, {T}: Target player mills three cards. (They put the top three cards of their library
//! into their graveyard.)
// End of the generated card header.
// Provisional (unread dff79ee0f7dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::PelargirSurvivor
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&SPENT_ONLY_0),
        Ability::activated(Cost::of(mana("{5}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
    ])
    .card();
