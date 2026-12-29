// Generated from the card store by `just card header`: notes go below the end marker.
//! Scheming Silvertongue {1}{B}
//! Creature — Vampire Warlock, 1/3
//!
//! Flying, lifelink
//! At the beginning of your second main phase, if you gained 2 or more life this turn, this
//! creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Sign in Blood {B}{B}
//! Sorcery
//!
//! Target player draws two cards and loses 2 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::SchemingSilvertongueSignInBlood,
    PrintedShape::SchemingSilvertongue,
    &[
        Printed::SchemingSilvertongue
            .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
            .abilities(&[Ability::triggered(
                &const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) },
            )
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&PREPARE)]),
        Printed::SignInBlood
            .abilities(&[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&sequence(&[
                    draw(target_player(), 2),
                    lose_life(target_player(), 2),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scheming Silvertongue is prepared after gaining life")
                .interaction(&[Card::ChaplainsBlessing])
                .battlefield(P0, &[Card::SchemingSilvertongueSignInBlood, Card::Plains])
                .hand(P0, &[Card::ChaplainsBlessing])
                .actions(&[
                    ME.casts(Card::ChaplainsBlessing),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::PostcombatMain),
                    Resolve,
                    ME.has(Zone::Exile, "Sign in Blood", 1),
                ]),
        ];
}
