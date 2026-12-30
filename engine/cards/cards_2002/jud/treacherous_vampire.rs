// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Vampire {4}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your
//! graveyard.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and has "When this creature dies, you lose 6 life."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_UNLESS_EXILE: Effect = unless(
    &sacrifice(this()),
    you(),
    Cost::part(&CostPart::Chosen(
        CostAction::Exile,
        Chosen {
            zone: Zone::Graveyard,
            filter: Filter::Any,
            other: false,
            measure: Measure::Count(1),
        },
    )),
);

pub static CARD: CardDef = Printed::TreacherousVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&SACRIFICE_UNLESS_EXILE),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&SACRIFICE_UNLESS_EXILE)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).says_you().refers(&[(1, Reference::Name)]),
        Wording::of_grant(0).says_you(),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(you(), 6))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAMPIRE: &str = Card::TreacherousVampire;
    const SEVEN: &[&str] = &[Prop::GreenCreature; 7];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("exiling a card from the graveyard keeps the Vampire")
            .battlefield(P0, &[VAMPIRE])
            .graveyard(P0, &[Prop::GreenCreature, Prop::Artifact])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VAMPIRE),
                Resolve,
                ME.chooses(DecisionKind::ChooseUpTo, Prop::GreenCreature),
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                ME.controls(VAMPIRE, 1),
            ]),
        Scenario::new("with threshold, sacrificing the Vampire costs its controller 6 life")
            .battlefield(P0, &[VAMPIRE])
            .graveyard(P0, SEVEN)
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VAMPIRE),
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                Resolve,
                ME.life(14),
                THEM.life(20),
            ]),
        Scenario::new("an empty graveyard leaves no exile payment to offer")
            .battlefield(P0, &[VAMPIRE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VAMPIRE),
                Resolve,
                ME.has(Zone::Graveyard, VAMPIRE, 1),
            ]),
        Scenario::new("with threshold, another creature dying costs nothing")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    VAMPIRE,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P0, SEVEN)
            .hand(P0, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.life(20),
            ]),
        Scenario::new("with threshold, returning the Vampire to hand costs nothing")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[VAMPIRE, Card::Island])
            .graveyard(P0, SEVEN)
            .hand(P0, &[Card::Unsummon])
            .actions(&[ME.casts(Card::Unsummon), Resolve, ME.life(20)]),
    ];
}
