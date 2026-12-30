// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth's Talent {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[+1]: Create three 1/1 white Soldier creature tokens."
//! Whenever you activate a loyalty ability of enchanted planeswalker, creatures you control get
//! +2/+2 and gain vigilance until end of turn.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Elspeth's Talent
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::ElspethsTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SOLDIER, 3))])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
