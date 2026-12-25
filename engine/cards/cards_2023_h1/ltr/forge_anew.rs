// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge Anew {2}{W}
//! Enchantment
//!
//! When this enchantment enters, return target Equipment card from your graveyard to the
//! battlefield.
//! During your turn, you may activate equip abilities any time you could cast an instant.
//! You may pay {0} rather than pay the equip cost of the first equip ability you activate during
//! each of your turns.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeAnew
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Equip(EquipRule::Timing),
            when: When::AsInstant,
        })
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Equip(EquipRule::FirstIsFree),
            when: When::AsUsual,
        }),
    ])
    .card();
