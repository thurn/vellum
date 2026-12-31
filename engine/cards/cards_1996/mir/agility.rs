// Generated from the card store by `just card header`: notes go below the end marker.
//! Agility {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flanking. (Whenever a creature without flanking blocks
//! this creature, the blocking creature gets -1/-1 until end of turn.)
// End of the generated card header.
// Provisional (unread 6ca46b2c1a0f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Agility
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLANKING),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::flanking()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a creature that gains protection from red sheds Agility and Jackhammer")
                .interaction(&[Card::Jackhammer, Card::KeeperOfKookus])
                .battlefield(
                    P0,
                    &[
                        Card::KeeperOfKookus,
                        Card::Jackhammer,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Agility])
                .actions(&[
                    ME.activates(Card::Jackhammer, 1),
                    Resolve,
                    ME.casts(Card::Agility),
                    Resolve,
                    ME.pt(Card::KeeperOfKookus, 4, 2),
                    ME.activates(Card::KeeperOfKookus, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::Agility, 1),
                    ME.controls(Card::Jackhammer, 1),
                    ME.pt(Card::KeeperOfKookus, 1, 1),
                ]),
        ];
}
