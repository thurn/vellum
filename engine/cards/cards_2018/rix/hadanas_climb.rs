// Generated from the card store by `just card header`: notes go below the end marker.
//! Hadana's Climb {1}{G}{U}
//! Legendary Enchantment
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
//! Then if that creature has three or more +1/+1 counters on it, transform Hadana's Climb.
//!
//! Winged Temple of Orazca
//! Legendary Land
//!
//! (Transforms from Hadana's Climb.)
//! {T}: Add one mana of any color.
//! {1}{G}{U}, {T}: Target creature you control gains flying and gets +X/+X until end of turn, where
//! X is its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = card_with_shape(
    Card::HadanasClimb,
    PrintedShape::HadanasClimb,
    &[
        Printed::HadanasClimb.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::You,
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(target(), CounterKind::PlusOne),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &transform(this()),
            ),
        ]))]),
        Printed::WingedTempleOfOrazca.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::activated(Cost::of(mana("{1}{G}{U}"), &[CostPart::TAP]))
                .where_x()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::FLYING),
                        Modification::plus_pt_by(
                            &Amount::Power(target()),
                            &Amount::Power(target()),
                        ),
                    ],
                    Duration::EndOfTurn,
                )),
        ]),
    ],
);
