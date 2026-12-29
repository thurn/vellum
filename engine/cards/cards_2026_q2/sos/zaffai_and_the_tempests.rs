// Generated from the card store by `just card header`: notes go below the end marker.
//! Zaffai and the Tempests {5}{U}{R}
//! Legendary Creature — Human Bard Sorcerer, 5/7
//!
//! Once during each of your turns, you may cast an instant or sorcery spell from your hand without
//! paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZaffaiAndTheTempests
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastFreeOnceEachTurn {
            spells: instant_or_sorcery(),
            from: ZoneSet::HAND,
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZAFFAI: &str = Card::ZaffaiAndTheTempests;
    const BOLT: &str = Card::LightningBolt;

    const fn can_cast(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BOLT,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Zaffai casts one instant a turn from hand for free")
                .interaction(&[BOLT])
                .battlefield(P0, &[ZAFFAI])
                .hand(P0, &[BOLT, BOLT])
                .actions(&[
                    can_cast(true),
                    Action::Cast {
                        player: P0,
                        card: BOLT,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE.with_keyed(3),
                    },
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    can_cast(false),
                ]),
        ];
}
