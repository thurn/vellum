// Generated from the card store by `just card header`: notes go below the end marker.
//! Old-Growth Troll {G}{G}{G}
//! Creature — Troll Warrior, 4/4
//!
//! Trample
//! When Old-Growth Troll dies, if it was a creature, return it to the battlefield. It's an Aura
//! enchantment with enchant Forest you control and "Enchanted Forest has '{T}: Add {G}{G}' and
//! '{1}, {T}, Sacrifice this land: Create a tapped 4/4 green Troll Warrior creature token with
//! trample.'"
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TROLL_WARRIOR: CardDef = Token::TrollWarriorToken.keywords(Keywords::TRAMPLE).card();

/// The Aura it returns as. It keeps the abilities it has as a creature card, so the Aura has
/// trample, and if it is a creature again as it dies it returns again.
static RETURNED: PutOnto = PutOnto {
    changed: &[
        Modification::SetTypes(Types::ENCHANTMENT),
        Modification::SetSubtype(Subtype::Aura),
        Modification::grant(0),
        Modification::grant(1),
    ],
    ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
};

pub static CARD: CardDef = Printed::OldGrowthTroll
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Is(Objects::TriggeredOn, creature()))
        .effect(&put_onto_battlefield(&RETURNED))])
    .grants(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Forest), yours()]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(2), Modification::grant(3)],
        }),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tapped_tokens(you(), &TROLL_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&TROLL_WARRIOR]);
