// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulblade Corrupter {4}{B}
//! Creature — Human Warrior, 3/3
//!
//! Partner with Soulblade Renewer (When this creature enters, target player may put Soulblade
//! Renewer into their hand from their library, then shuffle.)
//! Deathtouch
//! Whenever a creature with a +1/+1 counter on it attacks one of your opponents, that creature
//! gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::SoulbladeCorrupter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Soulblade Renewer")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Soulblade Renewer"),
        )),
        Ability::triggered(&TRIGGER_0.attacking(Players::EachOpponent)).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CORRUPTER: &str = Card::SoulbladeCorrupter;
    const COUNTED: Permanent =
        Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Soulblade Corrupter triggers when an opponent attacks another opponent")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[CORRUPTER])
            .permanents(P1, &[COUNTED])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                stack(1),
                Resolve,
                stack(0),
            ]),
        Scenario::new("Soulblade Corrupter ignores an attack on its controller")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[CORRUPTER])
            .permanents(P1, &[COUNTED])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                stack(0),
            ]),
        Scenario::new("Soulblade Corrupter ignores an attack on a planeswalker")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[CORRUPTER])
            .permanents(P1, &[COUNTED])
            .battlefield(P2, &[Prop::Planeswalker])
            .actions(&[
                THEM.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                stack(0),
            ]),
    ];
}
