// Generated from the card store by `just card header`: notes go below the end marker.
//! Tablet of Discovery {2}{R}
//! Artifact
//!
//! When this artifact enters, mill a card. You may play that card this turn. (To mill a card, put
//! the top card of your library into your graveyard.)
//! {T}: Add {R}.
//! {T}: Add {R}{R}. Spend this mana only to cast instant and sorcery spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::TabletOfDiscovery
    .abilities(&[
        when_enters(&sequence(&[mill(you(), 1), permit_milled_this_turn(you())])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2)).spent_only(&SPENT_ONLY_0),
    ])
    .card();
