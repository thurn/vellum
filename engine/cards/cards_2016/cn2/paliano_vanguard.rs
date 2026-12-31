// Generated from the card store by `just card header`: notes go below the end marker.
//! Paliano Vanguard {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Draft this card face up.
//! As you draft a creature card, you may reveal it, note its creature types, then turn this card
//! face down.
//! Other creatures you control of a type you noted for cards named Paliano Vanguard get +1/+1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalianoVanguard
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::NoteCreatureTypes),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::CreatureTypeNotedInDraft(Card::PalianoVanguard),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VANGUARD: &str = Card::PalianoVanguard;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const GOBLIN: &str = Card::RagingGoblin;
    const CHANGELING: &str = Card::WoodlandChangeling;

    const fn noted(creature_types: &'static [Subtype]) -> DraftNotes {
        DraftNotes {
            card: Card::PalianoVanguard,
            creature_types,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With no type noted, Paliano Vanguard gives nothing")
            .battlefield(P0, &[VANGUARD, BEARS])
            .actions(&[ME.pt(VANGUARD, 2, 2), ME.pt(BEARS, 2, 2)]),
        // The Goblin has both noted types and gets the bonus once.
        Scenario::new("Other creatures with a noted type get +1/+1 once")
            .noted_draft(
                P0,
                &[noted(&[
                    Subtype::Goblin,
                    Subtype::Berserker,
                    Subtype::Human,
                ])],
            )
            .battlefield(P0, &[VANGUARD, BEARS, GOBLIN])
            .battlefield(P1, &[GOBLIN])
            .actions(&[
                ME.pt(VANGUARD, 2, 2),
                ME.pt(BEARS, 2, 2),
                ME.pt(GOBLIN, 2, 2),
                THEM.pt(GOBLIN, 1, 1),
            ]),
        Scenario::new("A creature with every creature type has the noted one")
            .interaction(&[CHANGELING])
            .noted_draft(P0, &[noted(&[Subtype::Giant])])
            .battlefield(P0, &[VANGUARD, CHANGELING, GIANT, BEARS])
            .actions(&[
                ME.pt(CHANGELING, 3, 3),
                ME.pt(GIANT, 4, 4),
                ME.pt(BEARS, 2, 2),
            ]),
        // The second one is a Soldier, and each gives the other the bonus.
        Scenario::new("Two of them give each other the bonus and another creature two")
            .noted_draft(P0, &[noted(&[Subtype::Soldier, Subtype::Bear])])
            .battlefield(P0, &[VANGUARD, VANGUARD, BEARS])
            .actions(&[ME.pt(VANGUARD, 3, 3), ME.pt(BEARS, 4, 4)]),
        Scenario::new("A stolen Paliano Vanguard reads the types its new controller noted")
            .interaction(&[Card::RiseFromTheGrave])
            .noted_draft(P0, &[noted(&[Subtype::Bear])])
            .noted_draft(P1, &[noted(&[Subtype::Giant])])
            .hand(P0, &[Card::RiseFromTheGrave])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    BEARS,
                    GIANT,
                ],
            )
            .graveyard(P1, &[VANGUARD])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                ME.pt(BEARS, 3, 3),
                ME.pt(GIANT, 3, 3),
            ]),
        // No card of this game prints or gives Elk, so only the note names it.
        Scenario::new("A creature made a noted type that no card names gets the bonus")
            .interaction(&[Card::UnnaturalSelection])
            .noted_draft(P0, &[noted(&[Subtype::Elk])])
            .battlefield(
                P0,
                &[VANGUARD, BEARS, Card::UnnaturalSelection, Card::Island],
            )
            .actions(&[
                ME.pt(BEARS, 2, 2),
                ME.activates(Card::UnnaturalSelection, 0),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_named("Elk"),
                ME.pt(BEARS, 3, 3),
            ]),
    ];
}
