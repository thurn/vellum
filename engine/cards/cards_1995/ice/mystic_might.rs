// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Might {U}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Cumulative upkeep {1}{U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Enchanted land has "{T}: Target creature gets +2/+2 until end of turn."
// End of the generated card header.
// Provisional (unread b92495f89841, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticMight
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}{U}"))),
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
