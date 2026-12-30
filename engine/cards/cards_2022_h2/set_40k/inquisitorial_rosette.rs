// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitorial Rosette {2}
//! Artifact — Equipment
//!
//! Inquisition Agents — Whenever equipped creature attacks, create a 2/2 white Astartes Warrior
//! creature token with vigilance that's attacking. Then attacking creatures gain menace until end
//! of turn.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Inquisitorial Rosette
static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenW
    .keywords(Keywords::VIGILANCE)
    .card();

pub static CARD: CardDef = Printed::InquisitorialRosette
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            create_tokens_arriving(
                you(),
                &ASTARTES_WARRIOR,
                Amount::Fixed(1),
                Arrival {
                    tapped: false,
                    ..Arrival::attacking(each_opponent())
                },
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .flavor_words(&[FlavorWord::new(0, "Inquisition Agents")])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);
