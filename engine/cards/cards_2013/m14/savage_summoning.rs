// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Summoning {G}
//! Instant
//!
//! This spell can't be countered.
//! The next creature spell you cast this turn can be cast as though it had flash. That spell can't
//! be countered. That creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageSummoning
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
                    when: When::AsInstant,
                },
                cant_be_countered: true,
                enters_with: Some(CounterKind::PlusOne),
            }),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Savage Summoning gives a commander cast from the command zone a +1/+1 counter",
    )
    .interaction(&[Card::ProsshSkyraiderOfKher])
    .at(1, P0, TurnStep::PrecombatMain)
    .format(GameFormat::Commander)
    .battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Mountain,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[Card::SavageSummoning])
    .command_zone(P0, &[Card::ProsshSkyraiderOfKher])
    .command_zone(P1, &[Prop::Vanilla])
    .actions(&[
        Action::cast(P0, Card::SavageSummoning),
        Action::pass(P0),
        Action::cast(P0, Card::ProsshSkyraiderOfKher),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::SavageSummoning),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::ProsshSkyraiderOfKher,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::ProsshSkyraiderOfKher,
            token: false,
            power: 6,
            toughness: 6,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Kobolds of Kher Keep",
            count: 6,
        }),
    ])];
}
