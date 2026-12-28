// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Apple, 3 a.m.
//! Land
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! {5}, {T}: Create a 1/1 black Rat creature token for each opponent you have.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static RAT: CardDef = unprinted_token(
    "Rat Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Rat]),
    Colors::BLACK,
    Some((1, 1)),
)
.card();

pub static CARD: CardDef = Printed::BigApple3AM
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(
            &create_tokens_arriving(
                you(),
                &RAT,
                Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIG_APPLE: &str = Card::BigApple3AM;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Big Apple enters tapped, takes a color and later adds it")
                .hand(P0, &[BIG_APPLE, BOLT])
                .interaction(&[BOLT])
                .actions(&[
                    ME.plays(BIG_APPLE),
                    ME.chooses_color(Colors::RED),
                    ME.tapped(BIG_APPLE, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.tapped(BIG_APPLE, 1),
                    THEM.life(17),
                ]),
        ];
}
