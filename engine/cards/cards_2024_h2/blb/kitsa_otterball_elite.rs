// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsa, Otterball Elite {1}{U}
//! Legendary Creature — Otter Wizard, 1/3
//!
//! Vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {T}: Draw a card, then discard a card.
//! {2}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the
//! copy. Activate only if Kitsa's power is 3 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsaOtterballElite
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), yours()]),
            ))
            .only_if(&Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
