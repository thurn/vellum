// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Banneret {2}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Draft this card face up.
//! As you draft a creature card, you may reveal it, note its name, then turn this card face down.
//! As long as you control one or more creatures with a name you noted for cards named Noble
//! Banneret, this creature and those creatures get +1/+1 and have lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOTED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::NameNotedInDraft(Card::NobleBanneret),
]);

pub static CARD: CardDef = Printed::NobleBanneret
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::NoteCreatureName),
        // "This creature and those creatures": each once, when its own name is a noted one too.
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::AnyOf(&[Filter::OneOf(&this()), NOTED])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(NOTED)),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANNERET: &str = Card::NobleBanneret;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    const fn noted(names: &'static [&'static str]) -> DraftNotes {
        DraftNotes {
            card: Card::NobleBanneret,
            names,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With no name noted, Noble Banneret gives nothing")
            .battlefield(P0, &[BANNERET, BEARS])
            .actions(&[ME.pt(BANNERET, 3, 3), ME.pt(BEARS, 2, 2)]),
        Scenario::new("It and each creature with a noted name get +1/+1 and lifelink")
            .noted_draft(P0, &[noted(&[BEARS])])
            .battlefield(P0, &[BANNERET, BEARS, GIANT])
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .actions(&[
                ME.pt(BANNERET, 4, 4),
                ME.pt(BEARS, 3, 3),
                ME.pt(GIANT, 3, 3),
                THEM.pt(BEARS, 2, 2),
                ME.attacks_with(BANNERET),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
                ME.life(27),
            ]),
        Scenario::new("With no creature that has a noted name, nobody gets the bonus")
            .noted_draft(P0, &[noted(&[BEARS])])
            .battlefield(P0, &[BANNERET, GIANT])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.pt(BANNERET, 3, 3),
                ME.pt(GIANT, 3, 3),
                THEM.pt(BEARS, 2, 2),
            ]),
        // Its ruling: a Noble Banneret that is the only creature you control gets +1/+1.
        Scenario::new("Noble Banneret counts itself when its own name was noted")
            .noted_draft(P0, &[noted(&[BANNERET])])
            .battlefield(P0, &[BANNERET])
            .actions(&[
                ME.pt(BANNERET, 4, 4),
                ME.attacks_with(BANNERET),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.life(24),
            ]),
        Scenario::new("Two of them each give the bonus to a creature with a noted name")
            .noted_draft(P0, &[noted(&[BEARS])])
            .battlefield(P0, &[BANNERET, BANNERET, BEARS])
            .actions(&[ME.pt(BANNERET, 4, 4), ME.pt(BEARS, 4, 4)]),
        Scenario::new("A stolen Noble Banneret reads the names its new controller noted")
            .interaction(&[Card::RiseFromTheGrave])
            .noted_draft(P0, &[noted(&[GIANT])])
            .noted_draft(P1, &[noted(&[BEARS])])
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
            .graveyard(P1, &[BANNERET])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                ME.pt(BANNERET, 4, 4),
                ME.pt(BEARS, 2, 2),
                ME.pt(GIANT, 4, 4),
            ]),
    ];
}
