// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of Valor {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks alone, it gets +1/+1 until end of turn for each other
//! creature you control.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKS_ALONE: Trigger =
    Trigger::attacks_alone(vellum_card::Subject::AttachedTo, Players::EachPlayer);

// The attacker remains the subject even if the Equipment moves before the trigger resolves.
const OTHERS: Amount = Amount::Count(&permanents(Filter::All(&[
    creature_you_control(),
    Filter::Not(&Filter::OneOf(&that_card())),
])));

pub static CARD: CardDef = Printed::SigilOfValor
    .abilities(&[
        Ability::triggered(&ATTACKS_ALONE).effect(&modify(
            that_card(),
            &[Modification::plus_pt_by(&OTHERS, &OTHERS)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Only the other creature you control counts")
            .battlefield(
                P0,
                &[
                    Card::SigilOfValor,
                    Card::Forest,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                ],
            )
            .permanents(P1, &[Permanent::new(Prop::Flier).tapped()])
            .actions(&[
                ME.activates(Card::SigilOfValor, 1),
                ME.targets(Prop::GreenCreature),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.done_attacking(),
                Resolve,
                ME.pt(Prop::GreenCreature, 3, 3),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(Prop::GreenCreature, 2, 2),
            ])];
}
