// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivea, Beloved Battlemage {2}{W}
//! Legendary Creature — Human Wizard Warrior, 3/1
//!
//! Whenever a creature you control becomes blocked, you may untap it and remove it from combat.
//! {5}{W}{W}{W}, Sacrifice Nivea: Create an Akroma, Angel of Wrath token. (She's a {5}{W}{W}{W}
//! legendary 6/6 Angel creature with flying, first strike, vigilance, trample, haste, and
//! protection from black and from red.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

static AKROMA: CardDef = unprinted_token_with_cost(
    "Akroma, Angel of Wrath",
    mana("{5}{W}{W}{W}"),
    Supertypes::LEGENDARY,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Angel]),
    Colors::WHITE,
    Some((6, 6)),
)
.keywords(
    Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
)
.abilities(&[Ability::static_ability(&LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::AddProtection(Protection::Colors(
        Colors::BLACK.union(Colors::RED),
    ))],
})])
.named_only()
.card();

pub static CARD: CardDef = Printed::NiveaBelovedBattlemage
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &sequence(&[
                Effect::Untap(that_card()),
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    that_card(),
                ))),
            ]),
        )),
        Ability::activated(Cost::of(mana("{5}{W}{W}{W}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &AKROMA, 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&AKROMA]);
