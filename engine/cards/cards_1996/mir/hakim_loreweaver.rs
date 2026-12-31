// Generated from the card store by `just card header`: notes go below the end marker.
//! Hakim, Loreweaver {3}{U}{U}
//! Legendary Creature — Human Wizard, 2/4
//!
//! Flying
//! {U}{U}: Return target Aura card from your graveyard to the battlefield attached to Hakim.
//! Activate only during your upkeep and only if Hakim isn't enchanted.
//! {U}{U}, {T}: Destroy all Auras attached to Hakim.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HakimLoreweaver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}{U}")))
            .only_if(&Condition::All(&[
                Condition::During {
                    turn: Some(Players::You),
                    point: TurnPoint::Step(TurnStep::Upkeep),
                },
                Condition::Not(&Condition::Is(
                    Objects::This,
                    Filter::Enchanted { ours: false },
                )),
            ]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_attached(
                &onto_battlefield(target()),
                &Filter::OneOf(&Objects::This),
            )),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP])).effect(&destroy(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::This),
            ])),
        )),
    ])
    .card();
