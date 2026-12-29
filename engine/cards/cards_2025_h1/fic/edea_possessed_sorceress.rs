// Generated from the card store by `just card header`: notes go below the end marker.
//! Edea, Possessed Sorceress {2}{U}{B}{R}
//! Legendary Creature — Human Warlock, 2/5
//!
//! Ward {2}
//! At the beginning of combat on your turn, gain control of target creature an opponent controls
//! until end of turn. Untap that creature. It gains haste until end of turn.
//! Whenever a creature you control but don't own dies, return it to the battlefield under its
//! owner's control and you draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS_NOT_OWNED_CREATURE: Filter = Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::Owned(&Players::You)),
]);

pub static CARD: CardDef = Printed::EdeaPossessedSorceress
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(YOURS_NOT_OWNED_CREATURE),
        ))
        .effect(&sequence(&[
            return_to_battlefield(Objects::TriggeredOnIn(Zone::Graveyard)),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[
            (0, Reference::That(ReferenceNoun::Creature)),
            (1, Reference::It),
        ]),
        Wording::of(2)
            .joined(&[Join::And])
            .refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
