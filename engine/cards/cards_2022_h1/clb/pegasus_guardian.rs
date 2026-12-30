// Generated from the card store by `just card header`: notes go below the end marker.
//! Pegasus Guardian {5}{W}
//! Creature — Pegasus, 3/3
//!
//! Flying
//! At the beginning of your end step, if a permanent you controlled left the battlefield this turn,
//! create a 1/1 white Pegasus creature token with flying.
//!
//! Rescue the Foal {1}{W}
//! Instant — Adventure
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pegasus Guardian // Rescue the Foal
static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::PegasusGuardian,
    PrintedShape::PegasusGuardian,
    &[
        Printed::PegasusGuardian
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ))
                    .effect(&create_tokens(you(), &PEGASUS, 1)),
            ]),
        Printed::RescueTheFoal
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
                (0, Reference::That(ReferenceNoun::Card)),
                (1, Reference::It),
            ])]),
    ],
)
.creating(&[&PEGASUS]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
