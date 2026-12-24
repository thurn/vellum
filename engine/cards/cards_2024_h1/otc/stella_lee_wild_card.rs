// Generated from the card store by `just card header`: notes go below the end marker.
//! Stella Lee, Wild Card {1}{U}{R}
//! Legendary Creature — Human Rogue, 2/4
//!
//! Whenever you cast your second spell each turn, exile the top card of your library. Until the end
//! of your next turn, you may play that card.
//! {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
//! Activate only if you've cast three or more spells this turn.
// End of the generated card header.
// Provisional (unread fde843e0f5bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StellaLeeWildCard
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
