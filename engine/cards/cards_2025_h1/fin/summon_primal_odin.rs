// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Primal Odin {4}{B}{B}
//! Enchantment Creature — Saga Knight, 5/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gungnir — Destroy target creature an opponent controls.
//! II — Zantetsuken — This creature gains "Whenever this creature deals combat damage to a player,
//! that player loses the game."
//! III — Hall of Sorrow — Draw two cards. Each player loses 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonPrimalOdin
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&modify(
            this(),
            &[Modification::grant(0)],
            Duration::Indefinite,
        )),
        Ability::chapter(3).effect(&sequence(&[draw(you(), 2), lose_life(each_player(), 2)])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&lose_game(that_player())),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Gungnir"),
        FlavorWord::new(1, "Zantetsuken"),
        FlavorWord::new(2, "Hall of Sorrow"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
