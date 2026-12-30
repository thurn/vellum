// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of the Dead {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature card in a graveyard
//! When this Aura enters, if it's on the battlefield, it loses "enchant creature card in a
//! graveyard" and gains "enchant creature put onto the battlefield with this Aura." Put enchanted
//! creature card onto the battlefield tapped under your control and attach this Aura to it. When
//! this Aura leaves the battlefield, that creature's controller sacrifices it.
//! Enchanted creature gets +1/+1 and doesn't untap during its controller's untap step.
//! At the beginning of the upkeep of enchanted creature's controller, that player may pay {1}{B}.
//! If the player does, untap that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanceOfTheDead
    .abilities(&[
        Ability::spell().target(&TargetSpec::graveyard_card(creature())),
        when_enters(&sequence(&[
            modify(
                this(),
                &[Modification::lose(0), Modification::grant(0)],
                Duration::Indefinite,
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                linked: true,
                attacking: None,
                ..onto_battlefield_under(Objects::AttachedTo, Players::You)
            }),
            attach(this(), Objects::Those),
            delay_with(5, Objects::PutOntoBattlefieldWithThis),
        ]))
        .only_if(&Condition::OnBattlefield(Objects::This)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may_pay(that_player(), mana("{1}{B}")),
            if_then(Condition::Did, &Effect::Untap(Objects::AttachedTo)),
        ])),
        Ability::triggered(&Trigger::LEAVES.next()).effect(&sacrifice(carried_object())),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature().put_with_this())])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
