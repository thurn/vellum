// Generated from the card store by `just card header`: notes go below the end marker.
//! Strefan, Maurer Progenitor {2}{B}{R}
//! Legendary Creature — Vampire Noble, 3/2
//!
//! Flying
//! At the beginning of your end step, create a Blood token for each player who lost life this turn.
//! Whenever Strefan attacks, you may sacrifice two Blood tokens. If you do, you may put a Vampire
//! card from your hand onto the battlefield tapped and attacking. It gains indestructible until end
//! of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
use vellum_card::{Defenders, PutOnto};

pub static CARD: CardDef = Printed::StrefanMaurerProgenitor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &BLOOD,
                Amount::PlayersWho(
                    Players::EachPlayer,
                    &Condition::LostLifeThisTurn(Players::You),
                ),
                Arrival::NONE,
            ),
        ),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(
                    Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
                    2,
                )]),
            ),
            if_then(
                if_you_do(),
                &sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Subtype(Subtype::Vampire)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                        ..onto_battlefield(those())
                    }),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STREFAN: &str = Card::StrefanMaurerProgenitor;
    const VAMPIRE: &str = Card::VampireInterloper;
    const SHOCK: &str = Card::Shock;
    const MURDER: &str = Card::Murder;
    const MOUNTAIN: &str = Card::Mountain;
    const SWAMP: &str = Card::Swamp;
    const BLOOD: &str = "Blood Token";
    const TWO_BLOOD: &[Permanent] = &[Permanent::token(BLOOD), Permanent::token(BLOOD)];
    const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    /// Strefan attacks with two Blood tokens to hand and a Vampire in hand, against a player
    /// who holds removal.
    const fn attack(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[VAMPIRE, MURDER])
            .hand(P0, &[VAMPIRE])
            .hand(P1, &[MURDER])
            .battlefield(P0, &[STREFAN])
            .permanents(P0, TWO_BLOOD)
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A Blood for each player who lost life, however much they lost")
            .interaction(&[SHOCK])
            .hand(P0, &[SHOCK, SHOCK, SHOCK])
            .battlefield(P0, &[STREFAN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(SHOCK),
                ME.targets_player(ME),
                Resolve,
                COMBAT,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(BLOOD, 2),
            ]),
        attack("It gives the Vampire put onto the battlefield indestructible").actions(&[
            COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(STREFAN),
            stack(1),
            Resolve,
            ME.picks_up_to(BLOOD),
            ME.picks_up_to(VAMPIRE),
            ME.controls(BLOOD, 0),
            ME.attacking(VAMPIRE, 1),
            ME.tapped(VAMPIRE, 1),
            THEM.casts(MURDER),
            THEM.targets(VAMPIRE),
            ME.controls(VAMPIRE, 1),
        ]),
        attack("A declined sacrifice puts and grants nothing").actions(&[
            COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(STREFAN),
            stack(1),
            Resolve,
            ME.done_picking(),
            ME.controls(BLOOD, 2),
            ME.has(Zone::Hand, VAMPIRE, 1),
            THEM.casts(MURDER),
            ME.has(Zone::Graveyard, STREFAN, 1),
        ]),
        attack("The Vampire still arrives attacking when Strefan is gone").actions(&[
            COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(STREFAN),
            stack(1),
            THEM.casts(MURDER),
            ME.picks_up_to(BLOOD),
            ME.picks_up_to(VAMPIRE),
            ME.has(Zone::Graveyard, STREFAN, 1),
            ME.controls(VAMPIRE, 1),
            ME.tapped(VAMPIRE, 1),
            // Nothing is left to stop for, so its combat damage shows that it attacked.
            THEM.life(18),
        ]),
        Scenario::new("One Blood token is not enough to pay")
            .interaction(&[VAMPIRE])
            .hand(P0, &[VAMPIRE])
            .battlefield(P0, &[STREFAN])
            .permanents(P0, &[Permanent::token(BLOOD)])
            .actions(&[
                COMBAT,
                ME.passes(),
                ME.attacks_with(STREFAN),
                stack(1),
                Resolve,
                ME.controls(BLOOD, 1),
                ME.has(Zone::Hand, VAMPIRE, 1),
            ]),
        attack("Paying and then putting no Vampire grants nothing").actions(&[
            COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(STREFAN),
            stack(1),
            Resolve,
            ME.picks_up_to(BLOOD),
            ME.done_picking(),
            ME.controls(BLOOD, 0),
            ME.has(Zone::Hand, VAMPIRE, 1),
        ]),
    ];
}
