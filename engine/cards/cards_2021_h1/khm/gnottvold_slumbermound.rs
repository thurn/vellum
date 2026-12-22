// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnottvold Slumbermound
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {3}{R}{G}{G}, {T}, Sacrifice this land: Destroy target land. Create a 4/4 green Troll Warrior
//! creature token with trample.
// End of the generated card header.
// Phase draft f440e7c76980: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Gnottvold Slumbermound
static TROLL_WARRIOR: CardDef = Token::TrollWarriorToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::GnottvoldSlumbermound
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{3}{R}{G}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &TROLL_WARRIOR, 1),
        ])),
    ])
    .card()
    .creating(&[&TROLL_WARRIOR]);
