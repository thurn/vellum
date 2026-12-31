// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Nomads {2}{R}
//! Creature — Human Nomad, 2/2
//!
//! Desertwalk
//! Prevent all damage that would be dealt to this creature by Deserts.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const DESERT: Filter = Filter::Subtype(Subtype::Desert);

/// Desertwalk is a landwalk ability (CR 702.14a), so the defending player's permanent is asked
/// for as a land, which is what effects on landwalk look for.
const DESERT_LAND: Filter = Filter::All(&[Filter::Types(Types::LAND), DESERT]);

pub static CARD: CardDef = Printed::DesertNomads
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::DefendingPlayerControls(&DESERT_LAND),
        )),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: DESERT,
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NOMADS: &str = Card::DesertNomads;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Staff of the Ages lets a player with a Desert block desertwalk")
                .interaction(&[Card::Desert, Card::StaffOfTheAges])
                .battlefield(P0, &[NOMADS])
                .battlefield(P1, &[Card::Desert, Card::StaffOfTheAges, Prop::Vanilla])
                .actions(&[
                    ME.attacks_with(NOMADS),
                    Action::choose(P1, DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(20),
                ]),
        ];
}
