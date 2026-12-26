// Generated from the card store by `just card header`: notes go below the end marker.
//! Tales of Master Seshiro {4}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Put a +1/+1 counter on target creature or Vehicle you control. It gains vigilance until
//! end of turn.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Seshiro's Living Legacy
//! Enchantment Creature — Snake Warrior, 5/5
//!
//! Vigilance, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TalesOfMasterSeshiro,
    PrintedShape::TalesOfMasterSeshiro,
    &[
        Printed::TalesOfMasterSeshiro.abilities(&[
            Ability::chapters::<1, 2>()
                .target(&TargetSpec::permanent(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    yours(),
                ])))
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::VIGILANCE)],
                        Duration::EndOfTurn,
                    ),
                ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::SeshirosLivingLegacy.keywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
    ],
);
