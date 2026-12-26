// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrodin Besieged {2}{U}
//! Enchantment
//!
//! As this enchantment enters, choose Mirran or Phyrexian.
//! • Mirran — Whenever you cast an artifact spell, create a 1/1 colorless Myr artifact creature
//! token.
//! • Phyrexian — At the beginning of your end step, draw a card, then discard a card. Then if there
//! are fifteen or more artifact cards in your graveyard, target opponent loses the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MYR: CardDef = Token::MyrToken.card();
const ARTIFACTS_IN_GRAVEYARD: Objects =
    cards_in(Zone::Graveyard, &Players::You, Filter::Types(Types::ARTIFACT));

pub static CARD: CardDef = Printed::MirrodinBesieged
    .anchors(&["Mirran", "Phyrexian"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Types(Types::ARTIFACT)) },
        )
        .effect(&create_tokens(you(), &MYR, 1))
        .anchored(0),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                draw(you(), 1),
                discard(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&ARTIFACTS_IN_GRAVEYARD),
                        Comparison::AtLeast,
                        Amount::Fixed(15),
                    ),
                    &lose_game(target_player()),
                ),
            ]))
            .anchored(1),
    ])
    .card()
    .creating(&[&MYR]);
