// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin of House Markov {1}{B}
//! Legendary Creature — Human Noble, 1/4
//!
//! Lifelink
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! At the beginning of each of your postcombat main phases, if you gained 3 or more life this turn,
//! exile Sorin, then return him to the battlefield transformed under his owner's control.
//!
//! Sorin, Ravenous Neonate
//! Legendary Planeswalker — Sorin, loyalty 3
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! +2: Create a Food token.
//! −1: Sorin deals damage equal to the amount of life you gained this turn to any target.
//! −6: Gain control of target creature. It becomes a Vampire in addition to its other types. Put a
//! lifelink counter on it if you control a white permanent other than that creature or Sorin.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::SpecIx;

/// "A white permanent other than that creature or Sorin": read right after the instruction
/// that acts on that creature.
const ANOTHER_WHITE_PERMANENT: Objects =
    Objects::ExceptThose(&Objects::Other(&permanents(Filter::All(&[
        Filter::Colors(Colors::WHITE),
        yours(),
    ]))));

pub static CARD: CardDef = card_with_shape(
    Card::SorinOfHouseMarkov,
    PrintedShape::SorinOfHouseMarkov,
    &[
        Printed::SorinOfHouseMarkov
            .keywords(Keywords::LIFELINK)
            .abilities(&[
                Ability::EXTORT,
                Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))
                    .only_if(&you_gained_life_at_least(3))
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ]),
        Printed::SorinRavenousNeonate.abilities(&[
            Ability::EXTORT,
            // +2
            Ability::loyalty(2).effect(&create_tokens(you(), &FOOD, 1)),
            // −1
            Ability::loyalty(-1)
                .target(&TargetSpec::any_target())
                .effect(&Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                }),
            // −6
            Ability::loyalty(-6)
                .target(&TargetSpec::permanent(creature()))
                .effect(&sequence(&[
                    modify(target(), &[Modification::Control], Duration::Indefinite),
                    modify(
                        target(),
                        &[Modification::AddSubtype(Subtype::Vampire)],
                        Duration::Indefinite,
                    ),
                    if_then(
                        exists(&ANOTHER_WHITE_PERMANENT),
                        &add_counters(target(), CounterKind::Lifelink, 1),
                    ),
                ])),
        ]),
    ],
)
.creating(&[&FOOD]);
