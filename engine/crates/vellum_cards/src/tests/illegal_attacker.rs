//! A creature that must block an attacker which is an illegal target by now, played as a scenario
//! here instead of in the card's file. `card diverge` records an oracle that is wrong only when the
//! other oracle passes, and here both fail.
//!
//! Feral Contest says: "Put a +1/+1 counter on target creature you control. Another target creature
//! blocks it this turn if able." Its ruling of 2010-03-01 says of an illegal first target that "the
//! second targeted creature is still affected by the blocking restriction the spell imposes, so
//! it'll have to block the first targeted creature that turn if able." `XMage` drops the illegal
//! target from its list (`TargetImpl.isLegal`), so its requirement names no attacker, and Forge
//! reads the first entry of an empty list (`MustBlockEffect.resolve`) and throws an exception.

use vellum_card::Colors;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{CARDS, names, props};

const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ELK: &str = props::VANILLA.card;

const PROTECTED: Scenario =
    Scenario::new("the second creature must block a first target that has become illegal")
        .hand(P0, &[names::FERAL_CONTEST, names::SHELTER])
        .battlefield(
            P0,
            &[
                WOLF,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(names::FERAL_CONTEST),
            ME.casts(names::SHELTER),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            Resolve,
            // The illegal target got no counter.
            ME.pt(WOLF, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, ELK, 1),
        ]);

#[test]
fn an_attacker_that_is_an_illegal_target_must_still_be_blocked() {
    vellum_scenario::run(&CARDS, &PROTECTED).unwrap_or_else(|e| panic!("{e}"));
}
