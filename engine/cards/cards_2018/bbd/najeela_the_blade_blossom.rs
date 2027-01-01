// Generated from the card store by `just card header`: notes go below the end marker.
//! Najeela, the Blade-Blossom {2}{R}
//! Legendary Creature — Human Warrior, 3/2
//!
//! Whenever a Warrior attacks, you may have its controller create a 1/1 white Warrior creature
//! token that's tapped and attacking.
//! {W}{U}{B}{R}{G}: Untap all attacking creatures. They gain trample, lifelink, and haste until end
//! of turn. After this phase, there is an additional combat phase. Activate only during combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

const ATTACKERS: Objects = permanents(Filter::All(&[creature(), Filter::Attacking]));

pub static CARD: CardDef = Printed::NajeelaTheBladeBlossom
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Warrior)),
                )
            },
        )
        .effect(&may(
            you(),
            &create_attacking_tokens(
                controller_of(that_card()),
                &WARRIOR,
                1,
                Players::EachOpponent,
            ),
        )),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })
            .effect(&sequence(&[
                Effect::Untap(ATTACKERS),
                modify(
                    ATTACKERS,
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE
                            .union(Keywords::LIFELINK)
                            .union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
    ])
    .card()
    .creating(&[&WARRIOR]);
