// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Royal Guard {3}{W}{W}
//! Creature — Human Soldier, 2/5
//!
//! {T}: All combat damage that would be dealt to you by unblocked creatures this turn is dealt to
//! this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU_BY_UNBLOCKED: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::KjeldoranRoyalGuard
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::ReplaceDamage {
            matching: &TO_YOU_BY_UNBLOCKED,
            rewrite: Rewrite::DealtTo(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
