// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelob, Child of Ungoliant {4}{B}{G}
//! Legendary Creature — Spider Demon, 8/8
//!
//! Deathtouch, ward {2}
//! Other Spiders you control have deathtouch and ward {2}.
//! Whenever another creature dealt damage this turn by a Spider you controlled dies, create a token
//! that's a copy of that creature, except it's a Food artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life," and it loses all other card types.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WARD: Ability = Ability::ward(Cost::mana(mana("{2}")));

/// "A Spider you controlled": read as the damage was dealt.
const YOUR_SPIDER: Filter = Filter::All(&[Filter::Subtype(Subtype::Spider), yours()]);

pub static CARD: CardDef = Printed::ShelobChildOfUngoliant
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        WARD,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spider),
            ]))),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::Another(Filter::All(&[
                creature(),
                Filter::DealtDamageByMatchingThisTurn(&YOUR_SPIDER),
            ])),
        ))
        .effect(&create_copy_except(
            you(),
            Objects::TriggeredOn,
            ExceptIx::new(0),
        )),
    ])
    .grants(&[
        WARD,
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .excepts(&[CopyException(&[
        CopyChange::SetCardTypes(Types::ARTIFACT),
        CopyChange::CreatureType(Subtype::Food),
        CopyChange::Has(GrantIx::new(1)),
    ])])
    .card();
