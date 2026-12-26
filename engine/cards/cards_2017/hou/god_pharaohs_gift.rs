// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Pharaoh's Gift {7}
//! Artifact
//!
//! At the beginning of combat on your turn, you may exile a creature card from your graveyard. If
//! you do, create a token that's a copy of that card, except it's a 4/4 black Zombie. It gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodPharaohsGift
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exile(those()),
                ]),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        create_copy_except(you(), those(), ExceptIx::new(0)),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Zombie),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
