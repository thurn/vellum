// Generated from the card store by `just card header`: notes go below the end marker.
//! Lynde, Cheerful Tormentor {1}{U}{B}{R}
//! Legendary Creature — Human Warlock, 2/4
//!
//! Deathtouch
//! Whenever a Curse is put into your graveyard from the battlefield, return it to the battlefield
//! attached to you at the beginning of the next end step.
//! At the beginning of your upkeep, you may attach a Curse attached to you to one of your
//! opponents. If you do, draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LyndeCheerfulTormentor
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Curse)),
                )
                .whose(Players::You)
            },
        )
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_onto_attached_to_player(carried_object(), you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Curse),
                    Filter::AttachedToPlayer(&Players::You),
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            reattach_each_to_chosen_opponent(those()),
            if_then(if_you_do(), &draw(you(), 2)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfDeathsHold;
    const OTHER_CURSE: &str = Card::CurseOfExhaustion;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a Curse on an opponent returns attached to you and then goes to another opponent",
    )
    .seats(3)
    .interaction(&[CURSE, OTHER_CURSE, Card::Disenchant])
    .hand(P0, &[CURSE, OTHER_CURSE, Card::Disenchant])
    .battlefield(
        P0,
        &[
            Card::LyndeCheerfulTormentor,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .library(P0, &[Card::Island; 4])
    .library(P1, &[Card::Island; 4])
    .library(P2, &[Card::Island; 4])
    .actions(&[
        ME.casts(CURSE),
        ME.targets_player(Player(P1)),
        Resolve,
        ME.casts(Card::Disenchant),
        Resolve,
        Resolve,
        ME.casts(OTHER_CURSE),
        ME.targets_player(Player(P0)),
        Resolve,
        ME.passes(),
        ME.answers(DecisionKind::Attacker, Pick::Done),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.pt(Card::LyndeCheerfulTormentor, 1, 3),
        advance_to(4, TurnStep::Upkeep),
        Resolve,
        ME.yes(),
        ME.picks(CURSE),
        ME.chooses_player(Player(P2)),
        ME.pt(Card::LyndeCheerfulTormentor, 2, 4),
    ])];
}
