// Generated from the card store by `just card header`: notes go below the end marker.
//! Zack Fair {W}
//! Legendary Creature — Human Soldier, 0/1
//!
//! Zack Fair enters with a +1/+1 counter on it.
//! {1}, Sacrifice Zack Fair: Target creature you control gains indestructible until end of turn.
//! Put Zack Fair's counters on that creature and attach an Equipment that was attached to Zack Fair
//! to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZackFair
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                put_counters_of(this(), target()),
                choose(
                    you(),
                    Objects::WasAttachedToThis(&Filter::Subtype(Subtype::Equipment)),
                    Prompt::new(Purpose::AttachWhich).most(1),
                ),
                attach(those(), target()),
            ])),
    ])
    .card();
