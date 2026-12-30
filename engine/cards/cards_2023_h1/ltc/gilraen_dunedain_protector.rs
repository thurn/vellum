// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilraen, Dúnedain Protector {2}{W}
//! Legendary Creature — Human Noble, 2/3
//!
//! {2}, {T}: Exile another target creature you control. You may return that card to the battlefield
//! under its owner's control. If you don't, at the beginning of the next end step, return that card
//! to the battlefield under its owner's control with a vigilance counter and a lifelink counter on
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "With a vigilance counter and a lifelink counter on it", under its owner's control.
const WITH_COUNTERS: PutOnto = PutOnto {
    counters: &[
        (CounterKind::Vigilance, Amount::Fixed(1)),
        (CounterKind::Lifelink, Amount::Fixed(1)),
    ],
    ..onto_battlefield(carried_object())
};

pub static CARD: CardDef = Printed::GilraenDunedainProtector
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                    .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                may(you(), &return_to_battlefield(those())),
                if_then(
                    Condition::Not(&Condition::Did),
                    &delay_with(1, Objects::ExiledThisWay),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_onto_battlefield(&WITH_COUNTERS)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
