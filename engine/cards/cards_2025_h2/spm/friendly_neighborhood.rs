// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Neighborhood {3}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, create three 1/1 green and white Human Citizen creature tokens.
//! Enchanted land has "{1}, {T}: Target creature gets +1/+1 until end of turn for each creature you
//! control. Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_CITIZEN: CardDef = Token::HumanCitizenToken.card();
static CREATURES_YOU_CONTROL: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::FriendlyNeighborhood
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&create_tokens(you(), &HUMAN_CITIZEN, 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .as_a_sorcery()
            .effect(&modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &CREATURES_YOU_CONTROL,
                    toughness: &CREATURES_YOU_CONTROL,
                    signs: PtSigns::Plus,
                }],
                Duration::EndOfTurn,
            ))],
    )
    .card()
    .creating(&[&HUMAN_CITIZEN]);
