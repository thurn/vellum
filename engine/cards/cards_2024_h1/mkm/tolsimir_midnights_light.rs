// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolsimir, Midnight's Light {2}{G}{W}{W}
//! Legendary Creature — Elf Scout, 3/2
//!
//! Lifelink
//! When Tolsimir enters, create Voja Fenstalker, a legendary 5/5 green and white Wolf creature
//! token with trample.
//! Whenever a Wolf you control attacks, if Tolsimir attacked this combat, target creature an
//! opponent controls blocks that Wolf this combat if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static VOJA_FENSTALKER: CardDef = Token::VojaFenstalker.keywords(Keywords::TRAMPLE).card();

const A_WOLF_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[Filter::Subtype(Subtype::Wolf), yours()])),
);

pub static CARD: CardDef = Printed::TolsimirMidnightsLight
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        when_enters(&create_tokens(you(), &VOJA_FENSTALKER, 1)),
        Ability::triggered(&A_WOLF_ATTACKS)
            .only_if(&Condition::Is(Objects::This, Filter::AttackedThisCombat))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: Objects::TriggeredOn,
                    },
                    when: When::AsUsual,
                },
                duration: Duration::EndOfCombat,
            }),
    ])
    .card()
    .creating(&[&VOJA_FENSTALKER]);
