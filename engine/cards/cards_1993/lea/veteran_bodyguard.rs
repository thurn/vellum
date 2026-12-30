// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Bodyguard {3}{W}{W}
//! Creature — Human, 2/5
//!
//! As long as this creature is untapped, all damage that would be dealt to you by unblocked
//! creatures is dealt to this creature instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU_BY_UNBLOCKED: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

static UNTAPPED: Condition = Condition::Is(Objects::This, Filter::Not(&Filter::Tapped));

pub static CARD: CardDef = Printed::VeteranBodyguard
    .abilities(
        &[Ability::replacing(&Replacement::redirects_damage_matching(
            &TO_YOU_BY_UNBLOCKED,
            Objects::This,
        ))
        .only_if(&UNTAPPED)],
    )
    .card();
