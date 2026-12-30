// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Eminent One {2}{U}{B}{R}
//! Legendary Creature — Human Artificer, 5/4
//!
//! At the beginning of combat on your turn, create a token that's a copy of target noncreature
//! artifact you control, except its name is Mishra's Warform and it's a 4/4 Construct artifact
//! creature in addition to its other types. It gains haste until end of turn. Sacrifice it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishraEminentOne
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                noncreature(),
                yours(),
            ])))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::It),
        (5, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Mishra's Warform"),
        CopyChange::PowerToughness(4, 4),
        CopyChange::AddSubtype(Subtype::Construct),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISHRA: &str = Card::MishraEminentOne;
    const STONE: &str = Card::MindStone;
    const WARFORM: &str = "Mishra's Warform";
    const COUNTERPART: &str = Card::CacklingCounterpart;

    pub const SCENARIOS: &[Scenario] = &[
        // The size, name and types are copied. The haste and the sacrifice are of the first
        // Warform alone, so the second one is still there on the next turn.
        Scenario::new("a copy of Mishra's Warform is not sacrificed")
            .interaction(&[STONE, COUNTERPART])
            .battlefield(
                P0,
                &[MISHRA, STONE, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[COUNTERPART])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.token_pt(WARFORM, 4, 4),
                ME.has_subtype(WARFORM, Subtype::Construct, true),
                ME.casts(COUNTERPART),
                ME.targets(WARFORM),
                Resolve,
                ME.controls(WARFORM, 2),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(WARFORM, 1),
                ME.token_pt(WARFORM, 4, 4),
            ]),
    ];
}
