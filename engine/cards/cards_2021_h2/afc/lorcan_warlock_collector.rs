// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorcan, Warlock Collector {5}{B}{B}
//! Legendary Creature — Devil, 6/6
//!
//! Flying
//! Whenever a creature card is put into an opponent's graveyard from anywhere, you may pay life
//! equal to its mana value. If you do, put it onto the battlefield under your control. It's a
//! Warlock in addition to its other types.
//! If a Warlock you control would die, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The creature card in the graveyard, which is a new object there ([CR 400.7]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const BURIED: Objects = Objects::TriggeredOnIn(Zone::Graveyard);

static AS_A_WARLOCK: PutOnto = PutOnto {
    changed: &[Modification::AddSubtype(Subtype::Warlock)],
    ..onto_battlefield_under(BURIED, Players::You)
};

pub static CARD: CardDef = Printed::LorcanWarlockCollector
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::put_into_graveyard_from(ZoneSet::ALL, Subject::A(creature()))
                    .whose(Players::EachOpponent)
            },
        )
        .effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(mana(""), &[CostPart::LifeFor(&Amount::ManaValue(BURIED))]),
            ),
            if_then(if_you_do(), &put_onto_battlefield(&AS_A_WARLOCK)),
        ])),
        Ability::replacing(&Replacement::dies_to(
            &Filter::All(&[
                Filter::Subtype(Subtype::Warlock),
                Filter::Whose(&Players::You),
            ]),
            Zone::Exile,
        )),
    ])
    .wordings(&[Wording::of(0).says_put_onto().refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORCAN: &str = Card::LorcanWarlockCollector;

    /// Player 1 casts a creature with mana value 2 and player 0 counters it.
    const COUNTERED: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LORCAN, Card::Island, Card::Island])
        .hand(P0, &[Prop::Instant])
        .battlefield(P1, &[Card::Forest, Card::Forest])
        .hand(P1, &[Prop::GreenCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        COUNTERED
            .titled("a countered creature costs its mana value in life and becomes a Warlock")
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                ME.casts(Prop::Instant),
                Resolve,
                Resolve,
                ME.yes(),
                ME.life(18),
                ME.controls(Prop::GreenCreature, 1),
                ME.has_subtype(Prop::GreenCreature, Subtype::Warlock, true),
                ME.has_subtype(Prop::GreenCreature, Subtype::Bear, true),
            ]),
        COUNTERED
            .titled("unpaid, the creature card stays in its owner's graveyard")
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                ME.casts(Prop::Instant),
                Resolve,
                Resolve,
                ME.no(),
                ME.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        COUNTERED
            .titled("with less life than the mana value nothing can be paid")
            .life(P0, 1)
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                ME.casts(Prop::Instant),
                Resolve,
                ME.life(1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
