// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Protector {2}{W}{W}
//! Creature — Human Soldier, 3/4
//!
//! Flash
//! When this creature enters, exile a card from a graveyard.
//! Whenever you play a land or cast a spell, if it shares a card type with the exiled card, create
//! a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanTokenW.card();

/// "Exile a card from a graveyard."
static EXILE_A_CARD: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_linked(those()),
]);

/// "If it shares a card type with the exiled card".
static SHARES_A_CARD_TYPE: Condition = Condition::Is(
    Objects::TriggeredOn,
    Filter::SharesCardTypeWith(&Objects::ExiledWithThis),
);

pub static CARD: CardDef = Printed::CemeteryProtector
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&EXILE_A_CARD),
        Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::ALL))
            .only_if(&SHARES_A_CARD_TYPE)
            .effect(&create_tokens(you(), &HUMAN, 1)),
    ])
    .card()
    .creating(&[&HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cemetery Protector makes a Human for a land played after exiling a land")
            .battlefield(P0, &[Card::Plains; 5])
            .hand(P0, &[Card::CemeteryProtector, Card::Plains, Prop::Sorcery])
            .graveyard(P0, &[Card::Forest])
            .actions(&[
                ME.casts(Card::CemeteryProtector),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.plays(Card::Plains),
                stack(1),
                Resolve,
                ME.controls("Human Token", 1),
                ME.casts(Prop::Sorcery),
                ME.targets(Card::CemeteryProtector),
                Resolve,
                ME.controls("Human Token", 1),
            ]),
        // The spell is read as it last was on the stack (see CR 608.2h).
        Scenario::new("Cemetery Protector makes a Human for a spell countered in response")
            .battlefield(P0, &[Card::Plains; 5])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[Card::CemeteryProtector, Prop::Sorcery])
            .hand(P1, &[Prop::Instant])
            .graveyard(P1, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(Card::CemeteryProtector),
                Resolve,
                Resolve,
                ME.casts(Prop::Sorcery),
                stack(2),
                THEM.casts(Prop::Instant),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Sorcery, 1),
                ME.controls("Human Token", 1),
            ]),
    ];
}
