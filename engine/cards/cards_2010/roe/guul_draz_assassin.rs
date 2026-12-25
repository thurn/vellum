// Generated from the card store by `just card header`: notes go below the end marker.
//! Guul Draz Assassin {B}
//! Creature — Vampire Assassin, 1/1
//!
//! Level up {1}{B} ({1}{B}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 2-3
//! 2/2
//! {B}, {T}: Target creature gets -2/-2 until end of turn.
//! LEVEL 4+
//! 4/4
//! {B}, {T}: Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread f1f84c4d53dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuulDrazAssassin
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{B}"))),
        Ability::static_ability(&LayerSpec::leveled::<2, 3>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
