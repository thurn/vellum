// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Spark Hunter {3}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! At the beginning of combat on your turn, choose up to one target Vehicle you control. Until end
//! of turn, it becomes an artifact creature and gains haste.
//! +2: You may sacrifice an artifact or discard a card. If you do, draw a card.
//! 0: Create a 3/2 colorless Vehicle artifact token with crew 1.
//! −7: You get an emblem with "Whenever an artifact you control enters, this emblem deals 3 damage
//! to any target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VEHICLE: CardDef = Token::VehicleToken.abilities(&[Ability::crew(1)]).card();

pub static CARD: CardDef = Printed::ChandraSparkHunter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::loyalty(2).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::OneOf(&[
                        Cost::of(
                            ManaCost::NONE,
                            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
                        ),
                        Cost::of(ManaCost::NONE, &[CostPart::discard(Filter::Any)]),
                    ])],
                ),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::loyalty(0).effect(&create_tokens(you(), &VEHICLE, 1)),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&VEHICLE, &EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Chandra, Spark Hunter Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(3))])],
);
