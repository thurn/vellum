// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmute Artifact {U}{U}
//! Sorcery
//!
//! Sacrifice an artifact. If you do, search your library for an artifact card. If that card's mana
//! value is less than or equal to the sacrificed artifact's mana value, put it onto the
//! battlefield. If it's greater, you may pay {X}, where X is the difference. If you do, put it onto
//! the battlefield. If you don't, put it into its owner's graveyard. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_DEARER: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::Amount(&Amount::ManaValue(Objects::Sacrificed)),
);

static DIFFERENCE: Amount = Amount::Difference(
    &Amount::ManaValue(Objects::Those),
    &Amount::ManaValue(Objects::Sacrificed),
);

pub static CARD: CardDef = Printed::TransmuteArtifact
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
        if_then(
            if_you_do(),
            &sequence(&[
                search(
                    you(),
                    Filter::Types(Types::ARTIFACT),
                    Found::KeepWithoutShuffle,
                ),
                if_then(
                    exists(&those()),
                    &if_else(
                        Condition::Is(those(), NO_DEARER),
                        &put_onto_battlefield(&onto_battlefield(those())),
                        &sequence(&[
                            may_pay_cost(
                                you(),
                                Cost::of_parts(&[CostPart::GenericFor(&DIFFERENCE)]),
                            ),
                            if_else(
                                if_you_do(),
                                &put_onto_battlefield(&onto_battlefield(those())),
                                &put_into_graveyard(those()),
                            ),
                        ]),
                    ),
                ),
                shuffle(you()),
            ]),
        ),
    ]))])
    .card();
