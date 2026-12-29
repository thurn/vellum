// Generated from the card store by `just card header`: notes go below the end marker.
//! Adric, Mathematical Genius {1}{U}
//! Legendary Creature — Human Artificer, 1/1
//!
//! {2}{U}, {T}: Copy target activated or triggered ability you control. You may choose new targets
//! for the copy.
//! Ultimate Sacrifice — {1}{U}, Sacrifice Adric: Counter target activated or triggered ability.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdricMathematicalGenius
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell(target())),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::ability())
            .effect(&counter(target())),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .flavor_words(&[FlavorWord::new(1, "Ultimate Sacrifice")])
    .card();
