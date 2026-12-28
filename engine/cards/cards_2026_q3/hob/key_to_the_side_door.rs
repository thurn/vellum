// Generated from the card store by `just card header`: notes go below the end marker.
//! Key to the Side-Door {1}
//! Artifact
//!
//! {2}, {T}: Target creature can't be blocked this turn.
//! {1}, {T}, Discard a legendary card with the same name as a legendary permanent you control: Draw
//! two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY: Filter = Filter::Supertypes(Supertypes::LEGENDARY);
/// "A legendary permanent you control".
const KEPT: Objects = permanents(Filter::All(&[LEGENDARY, Filter::Whose(&Players::You)]));
/// "A legendary card with the same name as a legendary permanent you control".
const NAMESAKE: Filter = Filter::All(&[LEGENDARY, Filter::SameNameAs(&KEPT)]);

pub static CARD: CardDef = Printed::KeyToTheSideDoor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(NAMESAKE)],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOUND: &str = Card::IsamaruHoundOfKonda;
    const OTHER: &str = Card::YargleGluttonOfUrborg;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Key to the Side-Door discards a namesake of your legend to draw two")
            .interaction(&[HOUND])
            .at(2, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::KeyToTheSideDoor, HOUND])
            .hand(P0, &[HOUND])
            .library(P0, &[Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(Card::KeyToTheSideDoor, 1),
                Resolve,
                ME.has(Zone::Graveyard, HOUND, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        Scenario::new("Key to the Side-Door can't discard a namesake of their legend")
            .interaction(&[HOUND, OTHER])
            .at(2, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::KeyToTheSideDoor, OTHER])
            .hand(P0, &[HOUND, Card::Swamp])
            .battlefield(P1, &[HOUND])
            .actions(&[ME.can_activate(Card::KeyToTheSideDoor, false)]),
        Scenario::new("Key to the Side-Door can't discard a card that shares no name")
            .interaction(&[HOUND])
            .at(2, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::KeyToTheSideDoor, HOUND])
            .hand(P0, &[Card::Plains, Card::Swamp])
            .actions(&[ME.can_activate(Card::KeyToTheSideDoor, false)]),
    ];
}
