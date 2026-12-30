// Generated from the card store by `just card header`: notes go below the end marker.
//! Artistic Process {3}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Artistic Process deals 6 damage to target creature.
//! • Artistic Process deals 2 damage to each creature you don't control.
//! • Create a 3/3 blue and red Elemental creature token with flying. It gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenUr33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ArtisticProcess
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&yours()),
                ]))),
                amount: Amount::Fixed(2),
            },
            &[],
        ),
        Mode::new(
            &sequence(&[
                create_tokens(you(), &ELEMENTAL, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);
