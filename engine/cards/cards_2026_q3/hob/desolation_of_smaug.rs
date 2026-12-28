// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation of Smaug {2}{R}{R}
//! Sorcery
//!
//! Desolation of Smaug deals 3 damage to each non-Dragon creature.
//! Add four mana in any combination of colors. Spend this mana only to cast Dragon spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Dragon),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::DesolationOfSmaug
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Dragon)),
            ]))),
            amount: Amount::Fixed(3),
        },
        add_restricted_mana_in_any_combination(you(), Amount::Fixed(4), &DRAGON_SPELLS),
    ]))])
    .card();
