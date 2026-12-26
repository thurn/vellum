// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Whelp {2}{R}
//! Creature — Dragon, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever you activate an ability of a Sarkhan planeswalker, this creature deals 1 damage to any
//! target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansWhelp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::activates_any_ability_of(
        you(),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Subtype(Subtype::Sarkhan),
        ]),
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sarkhan's Whelp pings off a Sarkhan loyalty ability")
            .interaction(&[Card::SarkhanVol])
            .battlefield(P0, &[Card::SarkhansWhelp, Card::SarkhanVol])
            .actions(&[
                ME.activates(Card::SarkhanVol, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Sarkhan's Whelp pings off an ability granted to a Sarkhan")
            .interaction(&[Card::SarkhanVol, Card::IchormoonGauntlet])
            .battlefield(
                P0,
                &[
                    Card::SarkhansWhelp,
                    Card::SarkhanVol,
                    Card::IchormoonGauntlet,
                ],
            )
            .actions(&[
                ME.activates_granted(Card::SarkhanVol, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        // An artifact that becomes an artifact creature keeps its other types (CR 205.1b), so
        // Sarkhan is still a planeswalker when Cryptolith Rite lets it tap for mana. Two mana
        // take both creatures, and only Sarkhan's ability triggers.
        Scenario::new("Sarkhan's Whelp pings off a mana ability of a Sarkhan")
            .interaction(&[
                Card::SarkhanVol,
                Card::LiquimetalTorque,
                Card::RiseAndShine,
                Card::CryptolithRite,
                Card::MindStone,
            ])
            .battlefield(
                P0,
                &[
                    Card::SarkhansWhelp,
                    Card::SarkhanVol,
                    Card::LiquimetalTorque,
                    Card::CryptolithRite,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::RiseAndShine, Card::MindStone])
            .actions(&[
                ME.activates(Card::LiquimetalTorque, 1),
                ME.targets(Card::SarkhanVol),
                Resolve,
                ME.casts(Card::RiseAndShine),
                ME.targets(Card::SarkhanVol),
                Resolve,
                ME.tapped(Card::SarkhanVol, 0),
                ME.casts(Card::MindStone),
                ME.targets_player(THEM),
                ME.tapped(Card::SarkhanVol, 1),
                stack(2),
                Resolve,
                THEM.life(19),
                stack(1),
            ]),
    ];
}
