// Generated from the card store by `just card header`: notes go below the end marker.
//! Beorn the Fierce {3}{G}{G}
//! Legendary Creature — Bear Shapeshifter Warrior, 6/6
//!
//! Trample
//! Other Bears you control get +2/+2.
//! At the beginning of combat on your turn, put a trample counter on up to one target creature you
//! control. It becomes a Bear in addition to its other types. Then if you control three or more
//! Bears, draw two cards.
// End of the generated card header.
// Provisional (unread 6045bd8203a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeornTheFierce
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Bear),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::StopThen])
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Trample, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Bear)],
                    Duration::Indefinite,
                ),
                if_then(
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Bear),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &draw(you(), 2),
                ),
            ])),
    ])
    .card();
