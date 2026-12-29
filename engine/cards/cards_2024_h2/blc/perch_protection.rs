// Generated from the card store by `just card header`: notes go below the end marker.
//! Perch Protection {4}{W}{W}
//! Instant
//!
//! Gift an extra turn (You may promise an opponent a gift as you cast this spell. If you do, they
//! take an extra turn after this one.)
//! Create four 2/2 blue Bird creature tokens with flying. If the gift was promised, all permanents
//! you control phase out, and until your next turn, your life total can't change and you gain
//! protection from everything.
//! Exile Perch Protection.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_AN_EXTRA_TURN;

static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PerchProtection
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::gift_promised(&GIFT_AN_EXTRA_TURN),
        create_tokens(you(), &BIRD, 4),
        if_then(
            Condition::Paid(CastingKind::Gift),
            &sequence(&[
                phase_out(permanents(yours())),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Player(
                            PlayerRules::LIFE_CANT_CHANGE
                                .union(PlayerRules::PROTECTION_FROM_EVERYTHING),
                        ),
                        when: When::AsUsual,
                    },
                    Duration::UntilYourNextTurn,
                ),
            ]),
        ),
        exile(this()),
    ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&BIRD]);
