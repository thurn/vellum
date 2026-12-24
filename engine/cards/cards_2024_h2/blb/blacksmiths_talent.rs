// Generated from the card store by `just card header`: notes go below the end marker.
//! Blacksmith's Talent {R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, create a colorless Equipment artifact token named Sword with "Equipped
//! creature gets +1/+1" and equip {2}.
//! {2}{R}: Level 2
//! At the beginning of combat on your turn, attach target Equipment you control to up to one target
//! creature you control.
//! {3}{R}: Level 3
//! During your turn, equipped creatures you control have double strike and haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static SWORD: CardDef = Token::Sword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

pub static CARD: CardDef = Printed::BlacksmithsTalent
    .abilities(&[
        when_enters(&create_tokens(you(), &SWORD, 1)),
        Ability::level(2, Cost::mana(mana("{2}{R}"))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .at_class_level(2)
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
                TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
            ])
            .effect(&attach(target(), nth_target(1))),
        Ability::level(3, Cost::mana(mana("{3}{R}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), Filter::Equipped])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(
                Keywords::DOUBLE_STRIKE.union(Keywords::HASTE),
            )],
        })
        .at_class_level(3),
    ])
    .card()
    .creating(&[&SWORD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALENT: &str = Card::BlacksmithsTalent;
    const BEARER: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Blacksmith's Talent makes a Sword, attaches it and gives haste and double strike",
    )
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[TALENT, BEARER])
    .actions(&[
        ME.casts(BEARER),
        Resolve,
        ME.casts(TALENT),
        Resolve,
        Resolve,
        ME.controls("Sword", 1),
        ME.activates(TALENT, 1),
        Resolve,
        ME.activates(TALENT, 3),
        Resolve,
        ME.pt(BEARER, 2, 1),
        ME.passes(),
        // The Sword is the only Equipment, so the first target is not asked.
        // The one creature is then the target.
        ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
        Resolve,
        ME.pt(BEARER, 3, 2),
        ME.passes(),
        // The creature entered this turn: it attacks with haste and deals 3 damage twice.
        ME.attacks_with(BEARER),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(14),
    ])];
}
