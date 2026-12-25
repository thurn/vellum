// Generated from the card store by `just card header`: notes go below the end marker.
//! Master's Guide-Mural {3}{W}{U}
//! Artifact
//!
//! When this artifact enters, create a 4/4 white and blue Golem artifact creature token.
//! Craft with artifact {4}{W}{W}{U} ({4}{W}{W}{U}, Exile this artifact, Exile another artifact you
//! control or an artifact card from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Master's Manufactory
//! Artifact
//!
//! {T}: Create a 4/4 white and blue Golem artifact creature token. Activate only if this artifact
//! or another artifact entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Master's Guide-Mural
static GOLEM: CardDef = Token::GolemToken.card();

static ARTIFACT_ENTERED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::MastersGuideMural,
    PrintedShape::MastersGuideMural,
    &[
        Printed::MastersGuideMural.abilities(&[
            when_enters(&create_tokens(you(), &GOLEM, 1)),
            Ability::craft(Cost::of(
                mana("{4}{W}{W}{U}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::MastersManufactory.abilities(&[Ability::activated(Cost::TAP)
            .only_if(&ARTIFACT_ENTERED)
            .effect(&create_tokens(you(), &GOLEM, 1))]),
    ],
)
.creating(&[&GOLEM]);
