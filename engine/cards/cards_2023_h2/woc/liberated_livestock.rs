// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberated Livestock {5}{W}
//! Creature — Cat Bird Ox, 4/6
//!
//! When this creature dies, create a 1/1 white Cat creature token with lifelink, a 1/1 white Bird
//! creature token with flying, and a 2/4 white Ox creature token. For each of those tokens, you may
//! put an Aura card from your hand and/or graveyard onto the battlefield attached to it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Liberated Livestock
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();
static OX: CardDef = Token::OxToken.card();

pub static CARD: CardDef = Printed::LiberatedLivestock
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        create_tokens_together(you(), &[(&CAT, 1), (&BIRD, 1), (&OX, 1)]),
        Effect::Choice(ChoiceEffect::AttachToEach {
            recipients: those(),
            from: ZoneSet::of(Zone::Hand).union(ZoneSet::of(Zone::Graveyard)),
            filter: Filter::Subtype(Subtype::Aura),
        }),
    ]))])
    .card()
    .creating(&[&CAT, &BIRD, &OX]);
