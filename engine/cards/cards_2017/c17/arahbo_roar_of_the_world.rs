// Generated from the card store by `just card header`: notes go below the end marker.
//! Arahbo, Roar of the World {3}{G}{W}
//! Legendary Creature — Cat Avatar, 5/5
//!
//! Eminence — At the beginning of combat on your turn, if Arahbo is in the command zone or on the
//! battlefield, another target Cat you control gets +3/+3 until end of turn.
//! Whenever another Cat you control attacks, you may pay {1}{G}{W}. If you do, it gains trample and
//! gets +X/+X until end of turn, where X is its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_CAT_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Cat),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArahboRoarOfTheWorld
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Subtype(Subtype::Cat), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ))
            .eminence(),
        Ability::triggered(&ANOTHER_CAT_ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{G}{W}")),
                if_then(
                    if_you_do(),
                    &modify(
                        that_card(),
                        &[
                            Modification::AddKeywords(Keywords::TRAMPLE),
                            Modification::pt_by(
                                &Amount::Power(Objects::TriggeredOn),
                                &Amount::Power(Objects::TriggeredOn),
                                PtSigns::Plus,
                            ),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
