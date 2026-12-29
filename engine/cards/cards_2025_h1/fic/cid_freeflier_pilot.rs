// Generated from the card store by `just card header`: notes go below the end marker.
//! Cid, Freeflier Pilot {1}{W}
//! Legendary Creature — Human Warrior Pilot, 2/2
//!
//! Equipment and Vehicle spells you cast cost {1} less to cast.
//! Jump — During your turn, Cid has flying.
//! {2}, {T}: Return target Equipment or Vehicle card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CidFreeflierPilot
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Subtype(Subtype::Vehicle),
            ]),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Jump")])
    .card();

