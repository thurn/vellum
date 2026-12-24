// Generated from the card store by `just card header`: notes go below the end marker.
//! Cecil, Dark Knight {B}
//! Legendary Creature — Human Knight, 2/3
//!
//! Deathtouch
//! Darkness — Whenever Cecil deals damage, you lose that much life. Then if your life total is less
//! than or equal to half your starting life total, untap Cecil and transform it.
//!
//! Cecil, Redeemed Paladin
//! Legendary Creature — Human Knight, 4/4
//!
//! Lifelink
//! Protect — Whenever Cecil attacks, other attacking creatures gain indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You lose that much life. Then if your life total is less than or equal to half your starting
/// life total, untap Cecil and transform it."
static DARKNESS: Effect = sequence(&[
    Effect::LoseLife {
        player: you(),
        amount: Amount::Carried,
    },
    if_then(
        // A life total is whole, so it is at most a half exactly when it is at most that half
        // rounded down.
        Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Half {
                of: &Amount::StartingLife(Players::You),
                round_up: false,
            },
        ),
        &sequence(&[Effect::Untap(this()), transform(this())]),
    ),
]);

pub static CARD: CardDef = card_with_shape(
    Card::CecilDarkKnight,
    PrintedShape::CecilDarkKnight,
    &[
        Printed::CecilDarkKnight
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&DARKNESS)])
            .flavor_words(&[FlavorWord::new(0, "Darkness")]),
        Printed::CecilRedeemedPaladin
            .keywords(Keywords::LIFELINK)
            .abilities(&[whenever_attacks(&modify(
                Objects::Other(&permanents(Filter::All(&[creature(), Filter::Attacking]))),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ))])
            .flavor_words(&[FlavorWord::new(0, "Protect")]),
    ],
);
