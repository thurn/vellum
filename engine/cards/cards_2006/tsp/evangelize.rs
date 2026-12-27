// Generated from the card store by `just card header`: notes go below the end marker.
//! Evangelize {4}{W}
//! Sorcery
//!
//! Buyback {2}{W}{W} (You may pay an additional {2}{W}{W} as you cast this spell. If you do, put
//! this card into your hand as it resolves.)
//! Gain control of target creature of an opponent's choice they control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Evangelize
    .casting(&[CastingOption::Buyback(mana("{2}{W}{W}"))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature_of_opponents_choice_they_control())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVANGELIZE: &str = Card::Evangelize;
    const PLAINS: &[&str] = &[Card::Plains; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Evangelize takes the creature its opponent chooses")
            .battlefield(P0, PLAINS)
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[EVANGELIZE])
            .actions(&[
                ME.casts(EVANGELIZE),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 1),
                ME.has(Zone::Graveyard, EVANGELIZE, 1),
            ]),
        Scenario::new("Evangelize has its caster choose which opponent chooses")
            .seats(3)
            .battlefield(P0, PLAINS)
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Flier, Prop::GreenCreature])
            .hand(P0, &[EVANGELIZE])
            .actions(&[
                ME.casts(EVANGELIZE),
                ME.chooses_player(Player(P2)),
                Player(P2).targets(Prop::Flier),
                Resolve,
                ME.controls(Prop::Flier, 1),
                Player(P2).controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
