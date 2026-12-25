// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscape Master {2}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! {W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.
//! {B}{B}, {T}: Target player loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread d882315d9836, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscapeMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
