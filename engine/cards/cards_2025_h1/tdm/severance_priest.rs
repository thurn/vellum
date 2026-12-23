// Generated from the card store by `just card header`: notes go below the end marker.
//! Severance Priest {W}{B}{G}
//! Creature — Djinn Cleric, 3/3
//!
//! Deathtouch
//! When this creature enters, target opponent reveals their hand. You may choose a nonland card
//! from it. If you do, exile that card.
//! When this creature leaves the battlefield, the exiled card's owner creates an X/X white Spirit
//! creature token, where X is the mana value of the exiled card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenWXX
    .abilities(&[Ability::sized_by_x()])
    .card();

static EXILED_CARDS_SPIRIT: SizedTokens = SizedTokens {
    player: Players::OwnerOf(Objects::ExiledWithThis),
    token: &SPIRIT,
    count: Amount::Fixed(1),
    size: Amount::ManaValue(Objects::ExiledWithThis),
};

pub static CARD: CardDef = Printed::SeverancePriest
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                if_then(Condition::Did, &exile_linked(those())),
            ])),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&Effect::CreateSizedTokens(&EXILED_CARDS_SPIRIT)),
    ])
    .card()
    .creating(&[&SPIRIT]);
