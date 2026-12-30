// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscura Confluence {1}{W}{U}{B}
//! Instant
//!
//! Choose three. You may choose the same mode more than once.
//! • Until end of turn, target creature loses all abilities and has base power and toughness 1/1.
//! • Target creature connives. (Draw a card, then discard a card. If you discarded a nonland card,
//! put a +1/+1 counter on that creature.)
//! • Target player returns a creature card from their graveyard to their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

static CONNIVE: KeywordEffect = KeywordEffect::Connive {
    objects: target(),
    count: Amount::Fixed(1),
};

static RETURN_ONE: Effect = sequence(&[
    choose(
        target_player(),
        cards_in(Zone::Graveyard, &target_player(), creature()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::ObscuraConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &modify(
                        target(),
                        &[
                            Modification::LoseAllAbilities,
                            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                        ],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(&Effect::Keyword(&CONNIVE), &[TargetSpec::creature()]),
                Mode::new(&RETURN_ONE, &[TargetSpec::player()]),
            ],
        )
        .repeating(),
    )])
    .card();
