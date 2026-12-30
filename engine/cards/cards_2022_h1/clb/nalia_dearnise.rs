// Generated from the card store by `just card header`: notes go below the end marker.
//! Nalia de'Arnise {1}{W}{B}
//! Legendary Creature — Human Rogue, 3/3
//!
//! You may look at the top card of your library any time.
//! You may cast Cleric, Rogue, Warrior, and Wizard spells from the top of your library.
//! At the beginning of combat on your turn, if you have a full party, put a +1/+1 counter on each
//! creature you control and those creatures gain deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::NaliaDearnise
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::PARTY_MEMBER,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Party(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&sequence(&[
                add_counters(YOUR_CREATURES, CounterKind::PlusOne, 1),
                modify(
                    YOUR_CREATURES,
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
