// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy Seer {3}{G}
//! Creature — Elf Wizard, 1/1
//!
//! {2}{G}, {T}: Reveal any number of green cards in your hand. Target creature gets +X/+X until end
//! of turn, where X is the number of cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvySeer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                    filter: Filter::Colors(Colors::GREEN),
                }),
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::ThatMany,
                        &Amount::ThatMany,
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
