// Generated from the card store by `just card header`: notes go below the end marker.
//! Breya's Apprentice {2}{R}
//! Artifact Creature — Human Artificer, 2/3
//!
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! {T}, Sacrifice an artifact: Choose one —
//! • Exile the top card of your library. Until the end of your next turn, you may play that card.
//! • Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Breya's Apprentice
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BreyasApprentice
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated_modal(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ]),
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[
                        exile(top_of_library(&you(), 1)),
                        permit_cast(
                            you(),
                            those(),
                            Duration::EndOfYourNextTurn,
                            CastTerms::PLAIN.played(),
                        ),
                    ]),
                    &[],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(2, 0)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&THOPTER]);
