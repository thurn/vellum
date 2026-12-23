// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Esper Ramuh {2}{R}{R}
//! Enchantment Creature — Saga Wizard, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Judgment Bolt — This creature deals damage equal to the number of noncreature, nonland cards
//! in your graveyard to target creature an opponent controls.
//! II, III — Wizards you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of noncreature, nonland cards in your graveyard."
static SPELLS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[noncreature(), nonland()]),
);

pub static CARD: CardDef = Printed::SummonEsperRamuh
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&SPELLS),
            }),
        Ability::chapters::<2, 3>().effect(&modify(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Wizard), yours()])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Judgment Bolt")])
    .card();
