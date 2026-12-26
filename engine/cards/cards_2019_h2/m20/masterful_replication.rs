// Generated from the card store by `just card header`: notes go below the end marker.
//! Masterful Replication {5}{U}
//! Instant
//!
//! Choose one —
//! • Create two 3/3 colorless Golem artifact creature tokens.
//! • Choose target artifact you control. Each other artifact you control becomes a copy of that
//! artifact until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOLEM: CardDef = Token::GolemToken.card();

const OTHER_ARTIFACTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::MasterfulReplication
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &GOLEM, 2), &[]),
        Mode::new(
            &Effect::BecomeCopy {
                objects: OTHER_ARTIFACTS,
                of: target(),
                except: None,
                duration: Duration::EndOfTurn,
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            )],
        ),
    ]))])
    .card()
    .creating(&[&GOLEM]);
