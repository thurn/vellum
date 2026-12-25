// Generated from the card store by `just card header`: notes go below the end marker.
//! Barret, Avalanche Leader {2}{R}{G}
//! Legendary Creature — Human Rebel, 4/4
//!
//! Reach
//! Avalanche! — Whenever an Equipment you control enters, create a 2/2 red Rebel creature token.
//! At the beginning of combat on your turn, attach up to one target Equipment you control to target
//! Rebel you control.
// End of the generated card header.
// Provisional (unread b432f777bbdd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Barret, Avalanche Leader
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
);
static REBEL: CardDef = Token::RebelToken.card();

pub static CARD: CardDef = Printed::BarretAvalancheLeader
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &REBEL, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Rebel),
                        Filter::Whose(&Players::You),
                    ]),
                ),
            ])
            .effect(&attach(target(), nth_target(1))),
    ])
    .flavor_words(&[FlavorWord::new(0, "Avalanche!")])
    .card()
    .creating(&[&REBEL]);
