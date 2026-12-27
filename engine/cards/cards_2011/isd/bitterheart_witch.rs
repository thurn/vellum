// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitterheart Witch {4}{B}
//! Creature — Human Shaman, 1/2
//!
//! Deathtouch
//! When this creature dies, you may search your library for a Curse card, put it onto the
//! battlefield attached to target player, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterheartWitch
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Curse),
                Found::OntoBattlefieldAttachedToPlayer(target_player()),
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WITCH: &str = Card::BitterheartWitch;
    const CURSE: &str = Card::CurseOfBloodletting;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("when it dies, a Curse from the library enchants the targeted player")
                .interaction(&[CURSE, Card::LightningBolt])
                .battlefield(P0, &[WITCH, Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .library(P0, &[CURSE, Card::Swamp, Card::Swamp, Card::Swamp])
                .library(P1, &[Card::Forest; 4])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets(WITCH),
                    Resolve,
                    ME.has(Zone::Graveyard, WITCH, 1),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.yes(),
                    ME.chooses(DecisionKind::ChooseUpTo, CURSE),
                    ME.has(Zone::Battlefield, CURSE, 1),
                ]),
        ];
}
