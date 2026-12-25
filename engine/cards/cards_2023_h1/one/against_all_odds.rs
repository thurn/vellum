// Generated from the card store by `just card header`: notes go below the end marker.
//! Against All Odds {3}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Exile target artifact or creature you control, then return it to the battlefield under its
//! owner's control.
//! • Return target artifact or creature card with mana value 3 or less from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));
static ARTIFACT_OR_CREATURE_YOU_CONTROL: Filter =
    Filter::All(&[ARTIFACT_OR_CREATURE, Filter::Whose(&Players::You)]);
static RETURN_FILTER: Filter = Filter::All(&[
    ARTIFACT_OR_CREATURE,
    mana_value_at_most(3),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::AgainstAllOdds
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                &[TargetSpec::permanent(ARTIFACT_OR_CREATURE_YOU_CONTROL)],
            ),
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::graveyard_card(RETURN_FILTER)],
            ),
        ],
    ))])
    .card();
