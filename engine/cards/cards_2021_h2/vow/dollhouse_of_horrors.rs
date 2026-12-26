// Generated from the card store by `just card header`: notes go below the end marker.
//! Dollhouse of Horrors {5}
//! Artifact
//!
//! {1}, {T}, Exile a creature card from your graveyard: Create a token that's a copy of the exiled
//! card, except it's a 0/0 Construct artifact in addition to its other types and it has "This token
//! gets +1/+1 for each Construct you control." It gains haste until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Construct you control".
const CONSTRUCTS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Construct),
    yours(),
])));

pub static CARD: CardDef = Printed::DollhouseOfHorrors
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        ],
    ))
    .as_a_sorcery()
    .effect(&sequence(&[
        create_copy_except(you(), Objects::Paid(CostAction::Exile), ExceptIx::new(0)),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(0, 0),
        CopyChange::AddSubtype(Subtype::Construct),
        CopyChange::AddCardTypes(Types::ARTIFACT),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(
            &CONSTRUCTS_YOU_CONTROL,
            &CONSTRUCTS_YOU_CONTROL,
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOLLHOUSE: &str = Card::DollhouseOfHorrors;
    const FLIER: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dollhouse of Horrors makes a hasty Construct that counts itself")
            .battlefield(P0, &[DOLLHOUSE, Card::Island])
            .graveyard(P0, &[FLIER])
            .actions(&[
                ME.activates(DOLLHOUSE, 0),
                ME.has(Zone::Exile, FLIER, 1),
                Resolve,
                ME.token_pt(FLIER, 1, 1),
                ME.has_subtype(FLIER, Subtype::Construct, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FLIER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(19),
            ]),
        Scenario::new("Two Constructs from Dollhouses of Horrors count each other")
            .battlefield(P0, &[DOLLHOUSE, DOLLHOUSE, Card::Island, Card::Island])
            .graveyard(P0, &[FLIER, Prop::GreenCreature])
            .actions(&[
                ME.activates(DOLLHOUSE, 0),
                ME.picks(FLIER),
                Resolve,
                ME.token_pt(FLIER, 1, 1),
                ME.activates(DOLLHOUSE, 0),
                Resolve,
                ME.token_pt(FLIER, 2, 2),
                ME.token_pt(Prop::GreenCreature, 2, 2),
            ]),
    ];
}
