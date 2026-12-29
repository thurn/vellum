// Generated from the card store by `just card header`: notes go below the end marker.
//! Misfortune Teller {3}{B}
//! Creature — Human Warlock, 3/1
//!
//! Deathtouch
//! Whenever this creature enters or deals combat damage to a player, exile target card from a
//! graveyard. If it was a creature card, create a 2/2 black Rogue creature token. If it was a land
//! card, create a Treasure token. Otherwise, you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static ROGUE: CardDef = Token::RogueToken.card();

static REWARD: Effect = sequence(&[
    exile(target()),
    if_then(
        Condition::Is(Objects::ExiledThisWay, creature()),
        &create_tokens(you(), &ROGUE, 1),
    ),
    if_then(
        Condition::Is(Objects::ExiledThisWay, land()),
        &create_tokens(you(), &TREASURE, 1),
    ),
    if_then(
        Condition::Not(&Condition::Is(
            Objects::ExiledThisWay,
            Filter::AnyOf(&[creature(), land()]),
        )),
        &gain_life(you(), 3),
    ),
]);

static ANY_CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);

pub static CARD: CardDef = Printed::MisfortuneTeller
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&ANY_CARD)
            .effect(&REWARD),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&ANY_CARD)
            .effect(&REWARD)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&ROGUE, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TELLER: &str = Card::MisfortuneTeller;
    const ARBOR: &str = Card::DryadArbor;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Misfortune Teller gives both rewards for a land creature card and no life",
    )
    .hand(P0, &[TELLER])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
    .graveyard(P1, &[ARBOR])
    .actions(&[
        ME.casts(TELLER),
        Resolve,
        Resolve,
        THEM.has(Zone::Exile, ARBOR, 1),
        ME.controls(Token::RogueToken.name, 1),
        ME.controls(Token::TreasureToken.name, 1),
        ME.life(20),
    ])];
}
