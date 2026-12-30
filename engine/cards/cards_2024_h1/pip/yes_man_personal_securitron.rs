// Generated from the card store by `just card header`: notes go below the end marker.
//! Yes Man, Personal Securitron {2}{W}
//! Legendary Artifact Creature — Robot, 2/2
//!
//! {T}: Target opponent gains control of Yes Man. When they do, you draw two cards and put a quest
//! counter on Yes Man. Activate only during your turn.
//! Wild Card — When Yes Man leaves the battlefield, its owner creates a tapped 1/1 white Soldier
//! creature token for each quest counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::YesManPersonalSecuritron
    .abilities(&[
        Ability::activated(Cost::TAP)
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            draw(you(), 2),
            add_counters(this(), CounterKind::Quest, 1),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens_arriving(
            owner_of(Objects::TriggeredOn),
            &SOLDIER,
            Amount::Counters(Objects::This, CounterKind::Quest),
            Arrival::TAPPED,
        )),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And]).says_you_at(&[0]),
        Wording::of(2).refers(&[(2, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::new(2, "Wild Card")])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YES_MAN: &str = Card::YesManPersonalSecuritron;
    const SOLDIER: &str = "Soldier Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The new controller keeps Yes Man, and its owner gets the Soldier when it leaves.
        Scenario::new("Yes Man, Personal Securitron draws for you and its owner gets the Soldier")
            .interaction(&[Card::SwordsToPlowshares])
            .battlefield(P0, &[YES_MAN, Card::Plains])
            .hand(P0, &[Card::SwordsToPlowshares])
            .library(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(YES_MAN, 0),
                Resolve,
                THEM.controls(YES_MAN, 1),
                ME.has_cards(Zone::Hand, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                THEM.counters(YES_MAN, CounterKind::Quest, 1),
                ME.casts(Card::SwordsToPlowshares),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, YES_MAN, 1),
                THEM.controls(SOLDIER, 0),
                ME.controls(SOLDIER, 1),
                ME.tapped(SOLDIER, 1),
                THEM.controls(SOLDIER, 0),
            ]),
        // The second ability resolves first. The first then changes nothing, so it draws nothing.
        Scenario::new("Yes Man, Personal Securitron draws once when activated twice")
            .interaction(&[Card::DramaticReversal])
            .battlefield(P0, &[YES_MAN, Card::Island, Card::Island])
            .hand(P0, &[Card::DramaticReversal])
            .library(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.activates(YES_MAN, 0),
                ME.casts(Card::DramaticReversal),
                Resolve,
                ME.activates(YES_MAN, 0),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 2),
                THEM.counters(YES_MAN, CounterKind::Quest, 1),
            ]),
    ];
}
