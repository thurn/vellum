// Generated from the card store by `just card header`: notes go below the end marker.
//! Regna, the Redeemer {5}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Partner with Krav, the Unredeemed (When this creature enters, target player may put Krav into
//! their hand from their library, then shuffle.)
//! Flying
//! At the beginning of each end step, if your team gained life this turn, create two 1/1 white
//! Warrior creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::RegnaTheRedeemer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Krav, the Unredeemed")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Krav, the Unredeemed"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::GainedLifeThisTurn(Players::YOUR_TEAM))
            .effect(&create_tokens(you(), &WARRIOR, 2)),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REGNA: &str = Card::RegnaTheRedeemer;

    pub const SCENARIOS: &[Scenario] = &[
        // The Sorcery's controller gains 3 life as their creature leaves, here on the
        // opponent's turn.
        Scenario::new("Regna makes Warriors at an opponent's end step after you gain life")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[REGNA, Prop::Vanilla])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                THEM.casts(Prop::Sorcery),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.life(23),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.controls(Token::WarriorToken.name, 2),
            ]),
    ];
}
