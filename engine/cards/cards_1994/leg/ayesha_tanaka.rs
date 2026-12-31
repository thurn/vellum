// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayesha Tanaka {W}{W}{U}{U}
//! Legendary Creature — Human Artificer, 2/2
//!
//! Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are
//! blocked as a group. If any creatures with banding you control are blocking or being blocked by a
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! {T}: Counter target activated ability from an artifact source unless that ability's controller
//! pays {W}. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AyeshaTanaka
    .keywords(Keywords::BANDING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::ActivatedAbility,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&unless_pays(
            &counter(target()),
            its_controller(),
            mana("{W}"),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AYESHA: &str = Card::AyeshaTanaka;
    const ROD: &str = Card::RodOfRuin;
    const AEOLIPILE: &str = Card::Aeolipile;
    const RITUAL: &str = Card::DarkRitual;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The controller of the ability, of three players, is asked to pay")
            .interaction(&[ROD, RITUAL])
            .seats(3)
            .battlefield(P0, &[AYESHA, Card::Swamp])
            .hand(P0, &[RITUAL])
            .battlefield(
                P2,
                &[ROD, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.passes(),
                Player(P2).activates(ROD, 0),
                Player(P2).targets_player(ME),
                ME.activates(AYESHA, 0),
                Resolve,
                Player(P2).no(),
                stack(0),
                ME.life(20),
            ]),
        Scenario::new("Paying {W} keeps the ability")
            .interaction(&[ROD, RITUAL])
            .battlefield(P0, &[AYESHA, Card::Swamp])
            .hand(P0, &[RITUAL])
            .battlefield(
                P1,
                &[ROD, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.passes(),
                THEM.activates(ROD, 0),
                THEM.targets_player(ME),
                ME.activates(AYESHA, 0),
                Resolve,
                THEM.yes(),
                Resolve,
                ME.life(19),
            ]),
        Scenario::new("The ability of an artifact sacrificed as its cost is countered")
            .interaction(&[AEOLIPILE, RITUAL])
            .battlefield(P0, &[AYESHA, Card::Swamp])
            .hand(P0, &[RITUAL])
            .battlefield(P1, &[AEOLIPILE, Card::Plains, Card::Plains])
            .actions(&[
                ME.passes(),
                THEM.activates(AEOLIPILE, 0),
                THEM.targets_player(ME),
                ME.activates(AYESHA, 0),
                Resolve,
                THEM.no(),
                stack(0),
                ME.life(20),
            ]),
    ];
}
