// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Gore {B}{R}
//! Enchantment
//!
//! If a spell or ability would cause its controller to gain life, that player loses that much life
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfGore
    .abilities(&[Ability::replacing(&Replacement::LOSE_INSTEAD_OF_OWN_GAIN)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAIN: &str = Card::RainOfGore;
    const REVITALIZE: &str = Card::Revitalize;
    const COLLAR: &str = Card::BasiliskCollar;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const ANGEL: &str = Card::ExquisiteArchangel;
    const BANESLAYER: &str = Card::BaneslayerAngel;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player loses the life their own spell would have them gain")
            .interaction(&[REVITALIZE])
            .battlefield(P0, &[RAIN, Card::Plains, Card::Plains])
            .hand(P0, &[REVITALIZE])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[REVITALIZE])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(REVITALIZE),
                Resolve,
                ME.life(17),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(REVITALIZE),
                Resolve,
                THEM.life(17),
                ME.life(17),
            ]),
        // The spell's controller is not the player who gains the life.
        Scenario::new("a player gains the life that an opponent's spell gives them")
            .battlefield(P0, &[RAIN, Card::Plains])
            .hand(P0, &[Prop::Sorcery])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[ME.casts(Prop::Sorcery), Resolve, ME.life(20), THEM.life(23)]),
        // The ruling: combat damage is no spell or ability.
        Scenario::new("the lifelink of combat damage gains life")
            .interaction(&[BANESLAYER])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[RAIN, BANESLAYER])
            .actions(&[
                ME.attacks_with(BANESLAYER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.life(25),
            ]),
        Scenario::new("the lifelink of damage that an ability deals loses life")
            .interaction(&[COLLAR, SORCERER])
            .battlefield(P0, &[RAIN, COLLAR, SORCERER, Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(COLLAR, 1),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.life(19),
            ]),
        // The life total that the Angel's own ability would set is a gain of its controller's.
        Scenario::new("an ability that would set its controller's life total higher lowers it")
            .interaction(&[ANGEL, SORCERER])
            .life(P0, 1)
            .battlefield(P0, &[RAIN, ANGEL, SORCERER])
            .actions(&[
                ME.activates(SORCERER, 0),
                ME.targets_player(ME),
                Resolve,
                wins(THEM),
            ]),
        // The loss is no gain that the second could replace.
        Scenario::new("two of Rain of Gore replace a gain once")
            .interaction(&[REVITALIZE])
            .battlefield(P0, &[RAIN, RAIN, Card::Plains, Card::Plains])
            .hand(P0, &[REVITALIZE])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[ME.casts(REVITALIZE), Resolve, ME.life(17)]),
    ];
}
