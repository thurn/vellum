// Generated from the card store by `just card header`: notes go below the end marker.
//! Rionya, Fire Dancer {3}{R}{R}
//! Legendary Creature — Human Wizard, 3/4
//!
//! At the beginning of combat on your turn, create X tokens that are copies of another target
//! creature you control, where X is one plus the number of instant and sorcery spells you've cast
//! this turn. They gain haste. Exile them at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COPIES: Amount = Amount::Plus(
    1,
    &Amount::Tally(
        Players::You,
        Tally::InstantsAndSorceriesCast,
        Span::ThisTurn,
    ),
);

pub static CARD: CardDef = Printed::RionyaFireDancer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copies_arriving(you(), target(), COPIES, None, &Arrival::NONE),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
