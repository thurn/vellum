// Generated from the card store by `just card header`: notes go below the end marker.
//! Futurist Operative {3}{U}
//! Creature — Human Ninja, 3/4
//!
//! As long as this creature is tapped, it's a Human Citizen with base power and toughness 1/1 and
//! can't be blocked.
//! {2}{U}: Untap this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAPPED: Condition = Condition::Is(this(), Filter::Tapped);

pub static CARD: CardDef = Printed::FuturistOperative
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(TAPPED),
            modifications: &[
                Modification::SetSubtype(Subtype::Human),
                Modification::AddSubtype(Subtype::Citizen),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&TAPPED),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(this())),
    ])
    .card();
