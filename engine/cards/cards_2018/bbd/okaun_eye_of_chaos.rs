// Generated from the card store by `just card header`: notes go below the end marker.
//! Okaun, Eye of Chaos {4}{R}
//! Legendary Creature — Cyclops Berserker, 3/3
//!
//! Partner with Zndrsplt, Eye of Wisdom (When this creature enters, target player may put Zndrsplt
//! into their hand from their library, then shuffle.)
//! At the beginning of combat on your turn, flip a coin until you lose a flip.
//! Whenever a player wins a coin flip, double Okaun's power and toughness until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkaunEyeOfChaos
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Zndrsplt, Eye of Wisdom")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Zndrsplt, Eye of Wisdom"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&Effect::Choice(ChoiceEffect::FlipUntilLoss)),
        Ability::triggered(&Trigger::wins_coin_flip(Players::EachPlayer)).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OKAUN: &str = Card::OkaunEyeOfChaos;
    const ZNDRSPLT: &str = Card::ZndrspltEyeOfWisdom;
    /// "If you would flip a coin, instead flip two coins and ignore one."
    const THUMB: &str = Card::KrarksThumb;
    /// Okaun's "At the beginning of combat on your turn".
    const COMBAT: u8 = 2;
    /// Its "Whenever a player wins a coin flip", as numbered among its abilities.
    const WIN: u8 = 3;

    /// The first run is a win and a loss, and the second is four wins and a loss.
    const ONE_THEN_FOUR: u64 = 241;
    /// Of each two coins: both won, both won, then twice one of each.
    const DIFFER_AT_THE_THIRD: u64 = 32;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The first run's wins resolve before the second run starts")
            .interaction(&[ZNDRSPLT])
            .seed(ONE_THEN_FOUR)
            .battlefield(P0, &[OKAUN, ZNDRSPLT])
            .library(P0, &[Card::Island; 8])
            .actions(&[
                Action::order_trigger(P0, OKAUN, COMBAT),
                Action::order_trigger(P0, OKAUN, WIN),
                stack(3),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                Resolve,
                ME.pt(OKAUN, 6, 6),
                stack(1),
                Resolve,
                Action::order_trigger(P0, OKAUN, WIN),
                Action::order_trigger(P0, OKAUN, WIN),
                Action::order_trigger(P0, OKAUN, WIN),
                Action::order_trigger(P0, OKAUN, WIN),
                Resolve,
                stack(7),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 5),
                ME.pt(OKAUN, 96, 96),
            ]),
        Scenario::new("Two coins that differ are asked about before the next flip")
            .interaction(&[THUMB])
            .seed(DIFFER_AT_THE_THIRD)
            .battlefield(P0, &[OKAUN, THUMB])
            .actions(&[
                ME.yes(),
                ME.no(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.pt(OKAUN, 24, 24),
            ]),
    ];
}
