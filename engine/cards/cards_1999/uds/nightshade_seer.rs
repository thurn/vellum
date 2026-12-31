// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Seer {3}{B}
//! Creature — Human Wizard, 1/1
//!
//! {2}{B}, {T}: Reveal any number of black cards in your hand. Target creature gets -X/-X until end
//! of turn, where X is the number of cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightshadeSeer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                    filter: Filter::Colors(Colors::BLACK),
                }),
                modify(
                    target(),
                    &[Modification::minus_pt_by(
                        &Amount::ThatMany,
                        &Amount::ThatMany,
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
