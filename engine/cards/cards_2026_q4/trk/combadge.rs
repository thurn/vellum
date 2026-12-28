// Generated from the card store by `just card header`: notes go below the end marker.
//! Combadge {3}
//! Artifact — Communicator Equipment
//!
//! When you cast this spell, copy it. (The copy becomes a token.)
//! Equipped creature has "Whenever this creature attacks while you control another creature with a
//! Communicator attached to it, this creature can't be blocked this turn."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_LINKED: Condition = Condition::Compare(
    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::EquippedWith(&Filter::Subtype(Subtype::Communicator)),
    ])))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
pub static CARD: CardDef = Printed::Combadge
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_keeping_targets(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .grants(&[Trigger::ATTACKS
        .while_(&ANOTHER_LINKED)
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Combadge copies itself and the copy stays as a token")
                .hand(P0, &[Card::Combadge])
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .actions(&[
                    ME.casts(Card::Combadge),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.controls(Card::Combadge, 2),
                ]),
        ];
}
