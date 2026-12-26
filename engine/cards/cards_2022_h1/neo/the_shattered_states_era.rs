// Generated from the card store by `just card header`: notes go below the end marker.
//! The Shattered States Era {4}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Gain control of target creature until end of turn. Untap it. It gains haste until end of
//! turn.
//! II — Creatures you control get +1/+0 until end of turn.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Nameless Conqueror
//! Enchantment Creature — Human Samurai, 3/3
//!
//! Trample, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheShatteredStatesEra,
    PrintedShape::TheShatteredStatesEra,
    &[
        Printed::TheShatteredStatesEra.abilities(&[
            Ability::chapter(1)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    modify(target(), &[Modification::Control], Duration::EndOfTurn),
                    Effect::Untap(target()),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ])),
            Ability::chapter(2).effect(&modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::NamelessConqueror.keywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
    ],
);
