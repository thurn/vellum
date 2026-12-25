// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Feeding {B}
//! Instant
//!
//! Strive — This spell costs {2}{B} more to cast for each target beyond the first.
//! Any number of target creatures each get +1/+0 and gain lifelink until end of turn. (Damage dealt
//! by a creature with lifelink also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (unread 59b712015087, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelFeeding
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{B}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
