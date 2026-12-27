// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel of the Godhead {2}{W/U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is white, it gets +1/+1 and has lifelink. (Damage dealt by the
//! creature also causes its controller to gain that much life.)
//! As long as enchanted creature is blue, it gets +1/+1 and can't be blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelOfTheGodhead
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::WHITE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLUE),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::Colors(Colors::BLUE),
        )),
    ])
    .card();
