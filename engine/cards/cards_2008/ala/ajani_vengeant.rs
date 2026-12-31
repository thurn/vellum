// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Vengeant {2}{R}{W}
//! Legendary Planeswalker — Ajani, loyalty 3
//!
//! +1: Target permanent doesn't untap during its controller's next untap step.
//! −2: Ajani deals 3 damage to any target and you gain 3 life.
//! −7: Destroy all lands target player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniVengeant
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&skip_next_untap(target())),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ])),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::player())
            .effect(&destroy(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::LAND),
            ))),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Ajani Vengeant keeps Sublime Archangel tapped through the next untap step",
    )
    .interaction(&[Card::SublimeArchangel])
    .battlefield(P0, &[Card::SublimeArchangel])
    .battlefield(P1, &[Card::AjaniVengeant])
    .library(P0, &[Card::Island; 6])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        ME.attacks_with(Card::SublimeArchangel),
        ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.activates(Card::AjaniVengeant, 0),
        THEM.targets(Card::SublimeArchangel),
        Resolve,
        advance_to(3, TurnStep::Draw),
        ME.tapped(Card::SublimeArchangel, 1),
        THEM.life(15),
    ])];
}
