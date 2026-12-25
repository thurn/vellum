// Generated from the card store by `just card header`: notes go below the end marker.
//! Citizen's Crowbar {1}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 green and white Citizen creature token, then attach
//! this Equipment to it.
//! Equipped creature gets +1/+1 and has "{W}, {T}, Sacrifice Citizen's Crowbar: Destroy target
//! artifact or enchantment."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Citizen's Crowbar
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::CitizensCrowbar
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &CITIZEN, 1),
            Effect::Attach {
                objects: this(),
                to: Objects::Those,
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::sacrifice_granter()],
    ))
    .target(&TargetSpec::permanent(Filter::Types(
        Types::ARTIFACT.union(Types::ENCHANTMENT),
    )))
    .effect(&destroy(target()))])
    .card()
    .creating(&[&CITIZEN]);
