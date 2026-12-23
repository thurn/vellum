// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Primal Garuda {3}{W}
//! Enchantment Creature — Saga Harpy, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Aerial Blast — This creature deals 4 damage to target tapped creature an opponent controls.
//! II, III — Slipstream — Another target creature you control gets +1/+0 and gains flying until end
//! of turn.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonPrimalGaruda
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Tapped,
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::chapters::<2, 3>()
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Aerial Blast"),
        FlavorWord::new(1, "Slipstream"),
    ])
    .card();
