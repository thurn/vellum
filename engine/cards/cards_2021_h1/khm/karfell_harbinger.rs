// Generated from the card store by `just card header`: notes go below the end marker.
//! Karfell Harbinger {1}{U}
//! Creature — Zombie Wizard, 1/3
//!
//! {T}: Add {U}. Spend this mana only to foretell a card from your hand or cast an instant or
//! sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_FORETELLING: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::FORETELL),
    rider: None,
};

pub static CARD: CardDef = Printed::KarfellHarbinger
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&FOR_FORETELLING)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("karfell harbinger's mana pays for an instant or sorcery")
                .interaction(&["Obsessive Search"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Karfell Harbinger"])
                .hand(P0, &["Obsessive Search"])
                .library(P0, &["Island"; 20])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Obsessive Search"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Obsessive Search"),
                        count: 1,
                    }),
                ]),
        ];
}
