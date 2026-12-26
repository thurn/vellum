// Generated from the card store by `just card header`: notes go below the end marker.
//! Wedding Invitation {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {T}, Sacrifice this artifact: Target creature can't be blocked this turn. If it's a Vampire, it
//! also gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 671b95ad8c2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WeddingInvitation
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Subtype(Subtype::Vampire),
                    ),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::LIFELINK)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
