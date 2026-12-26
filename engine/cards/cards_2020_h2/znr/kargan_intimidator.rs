// Generated from the card store by `just card header`: notes go below the end marker.
//! Kargan Intimidator {1}{R}
//! Creature — Human Warrior, 3/1
//!
//! Cowards can't block Warriors.
//! {1}: Choose one that hasn't been chosen this turn —
//! • This creature gets +1/+1 until end of turn.
//! • Target creature becomes a Coward until end of turn.
//! • Target Warrior gains trample until end of turn.
// End of the generated card header.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            &[],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::SetSubtype(Subtype::Coward)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Warrior),
            ]))],
        ),
    ],
);

pub static CARD: CardDef = Printed::KarganIntimidator
    .abilities(&[
        Ability::rule_change(&blocked_by(
            permanents(Filter::Subtype(Subtype::Warrior)),
            BlockedBy::Matching(&Filter::Subtype(Subtype::Coward)),
        )),
        Ability::activated(Cost::mana(mana("{1}"))).choosing(&MODES),
    ])
    .card();
