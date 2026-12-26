// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Therapist {B}
//! Creature — Horror, 1/1
//!
//! Menace
//! At the beginning of your first main phase, you may sacrifice a creature. When you do, choose a
//! nonland card name, then target player reveals their hand and discards all cards with that name.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = nonland();

pub static CARD: CardDef = Printed::CabalTherapist
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
                ),
                reflexive(Condition::Did, 1),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose_name_among(you(), &NONLAND),
                reveal(hand_of(&target_player())),
                discard_cards(cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Chosen(ChosenKind::CardName),
                )),
            ])),
    ])
    .card();
