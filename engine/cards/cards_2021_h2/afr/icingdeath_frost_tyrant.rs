// Generated from the card store by `just card header`: notes go below the end marker.
//! Icingdeath, Frost Tyrant {2}{W}{W}
//! Legendary Creature — Dragon, 4/3
//!
//! Flying, vigilance
//! When Icingdeath, Frost Tyrant dies, create Icingdeath, Frost Tongue, a legendary white Equipment
//! artifact token with "Equipped creature gets +2/+0," "Whenever equipped creature attacks, tap
//! target creature defending player controls," and equip {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ICINGDEATH_FROST_TONGUE: CardDef = unprinted_token(
    "Icingdeath, Frost Tongue",
    Supertypes::LEGENDARY,
    Types::ARTIFACT,
    Subtypes::of(&[Subtype::Equipment]),
    Colors::WHITE,
    None,
)
.abilities(&[
    Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    }),
    Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::AttachedTo,
            )
        },
    )
    .target(
        &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
            .that_player_controls(),
    )
    .effect(&Effect::Tap(target())),
    Ability::equip(ManaCost::generic(2)),
])
.card();

pub static CARD: CardDef = Printed::IcingdeathFrostTyrant
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &ICINGDEATH_FROST_TONGUE,
        1,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&ICINGDEATH_FROST_TONGUE]);
