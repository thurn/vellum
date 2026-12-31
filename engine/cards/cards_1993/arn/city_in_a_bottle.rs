// Generated from the card store by `just card header`: notes go below the end marker.
//! City in a Bottle {2}
//! Artifact
//!
//! Whenever one or more other nontoken permanents with a name originally printed in the Arabian
//! Nights expansion are on the battlefield, their controllers sacrifice them.
//! Players can't cast spells or play lands with a name originally printed in the Arabian Nights
//! expansion.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "With a name originally printed in the Arabian Nights expansion", a name that this artifact has
/// too, so that no player can cast another City in a Bottle.
const FROM_ARABIAN_NIGHTS: Filter = Filter::NameFirstPrintedIn(FirstPrinted::Arn);

/// "Other nontoken permanents with a name originally printed in the Arabian Nights expansion."
const OTHERS: Objects =
    Objects::Other(&permanents(Filter::All(&[nontoken(), FROM_ARABIAN_NIGHTS])));

pub static CARD: CardDef = Printed::CityInABottle
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&OTHERS),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )))
        .effect(&sacrifice(OTHERS)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(FROM_ARABIAN_NIGHTS),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayMatchingLands(&FROM_ARABIAN_NIGHTS),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CITY: &str = Card::CityInABottle;
    const APE: &str = Card::KirdApe;
    const DESERT: &str = Card::Desert;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("every player sacrifices their permanents first printed in Arabian Nights")
            .interaction(&[APE, DESERT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, APE])
            .battlefield(P1, &[APE, DESERT, Prop::Vanilla])
            .hand(P0, &[CITY])
            .actions(&[
                ME.casts(CITY),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.controls(CITY, 1),
                ME.has(Zone::Graveyard, APE, 1),
                THEM.has(Zone::Graveyard, APE, 1),
                THEM.has(Zone::Graveyard, DESERT, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // Passing and playing Forest are left, not Kird Ape, Desert or another City in a Bottle.
        Scenario::new("no player can cast or play what was first printed in Arabian Nights")
            .interaction(&[APE, DESERT])
            .battlefield(P0, &[CITY, Card::Mountain, Card::Mountain])
            .hand(P0, &[APE, DESERT, CITY, Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new("an opponent can't either, and other cards are as playable as ever")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[APE, DESERT])
            .battlefield(P0, &[CITY])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[APE, DESERT, Card::Forest])
            .actions(&[
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.plays(Card::Forest),
                THEM.controls(Card::Forest, 1),
            ]),
        // Each is a permanent with such a name to the other. The ability of the first to go is still
        // on the stack.
        Scenario::new("two of them sacrifice each other")
            .battlefield(P0, &[CITY])
            .battlefield(P1, &[CITY])
            .actions(&[
                stack(2),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, CITY, 1),
                THEM.has(Zone::Graveyard, CITY, 1),
            ]),
        Scenario::new("City in a Bottle sacrifices Camel and stops Desert Nomads being cast")
            .interaction(&[Card::Camel, Card::DesertNomads])
            .battlefield(
                P0,
                &[
                    Card::Camel,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::CityInABottle, Card::DesertNomads])
            .actions(&[
                ME.casts(Card::CityInABottle),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Card::Camel, 1),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: Card::DesertNomads,
                    available: false,
                }),
            ]),
    ];
}
