// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Bahamut {9}
//! Enchantment Creature — Saga Dragon, 9/9
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II — Destroy up to one target nonland permanent.
//! III — Draw two cards.
//! IV — Mega Flare — This creature deals damage equal to the total mana value of other permanents
//! you control to each opponent.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonBahamut
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::permanent(nonland()).optional())
            .effect(&destroy(target())),
        Ability::chapter(3).effect(&draw(you(), 2)),
        Ability::chapter(4).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::EachOpponent),
            amount: Amount::ManaValue(Objects::Other(&permanents(yours()))),
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Mega Flare")])
    .card();
