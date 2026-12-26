// Generated from the card store by `just card header`: notes go below the end marker.
//! Dowsing Dagger {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, target opponent creates two 0/2 green Plant creature tokens with
//! defender.
//! Equipped creature gets +2/+1.
//! Whenever equipped creature deals combat damage to a player, you may transform this Equipment.
//! Equip {2}
//!
//! Lost Vale
//! Land
//!
//! (Transforms from Dowsing Dagger.)
//! {T}: Add three mana of any one color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dowsing Dagger // Lost Vale
use vellum_card::{Dealing, DealtTo, SpecIx, Subject};
static PLANT: CardDef = Token::PlantToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = card_with_shape(
    Card::DowsingDagger,
    PrintedShape::DowsingDagger,
    &[
        Printed::DowsingDagger.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::opponent())
                .effect(&create_tokens(Players::Target(SpecIx::new(0)), &PLANT, 2)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(2, 1)],
            }),
            Ability::triggered(&Trigger::deals_damage(
                Subject::AttachedTo,
                Dealing::Combat,
                DealtTo::Player,
            ))
            .effect(&may(you(), &transform(this()))),
            Ability::equip(mana("{2}")),
        ]),
        Printed::LostVale.abilities(&[Ability::tap_for_mana(ManaSet::any_color(3))]),
    ],
)
.creating(&[&PLANT]);
