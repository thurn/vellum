// Generated from the card store by `just card header`: notes go below the end marker.
//! Urge to Feed {B}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn. You may tap any number of untapped Vampire
//! creatures you control. If you do, put a +1/+1 counter on each of those Vampires.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrgeToFeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            sequence(&[
                choose_any_number(
                    you(),
                    permanents(Filter::All(&[
                        creature_you_control(),
                        Filter::Subtype(Subtype::Vampire),
                        Filter::Not(&Filter::Tapped),
                    ])),
                    Prompt::new(Purpose::Choose),
                ),
                Effect::Tap(those()),
            ]),
            add_counters(those(), CounterKind::PlusOne, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const URGE: &str = Card::UrgeToFeed;
    const HIGHBORN: &str = Card::KalastriaHighborn;
    const ANOWON: &str = Card::AnowonTheRuinSage;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("each tapped Vampire gets one counter")
        .interaction(&[HIGHBORN, ANOWON])
        .battlefield(P0, &[HIGHBORN, ANOWON, Card::Swamp, Card::Swamp])
        .battlefield(P1, &[Prop::Vanilla])
        .hand(P0, &[URGE])
        .actions(&[
            ME.casts(URGE),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.picks_up_to(HIGHBORN),
            ME.picks_up_to(ANOWON),
            ME.tapped(HIGHBORN, 1),
            ME.tapped(ANOWON, 1),
            ME.counters(HIGHBORN, CounterKind::PlusOne, 1),
            ME.counters(ANOWON, CounterKind::PlusOne, 1),
        ])];
}
