// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya the Inexorable {3}{W}{B}
//! Legendary Planeswalker — Kaya, loyalty 5
//!
//! +1: Put a ghostform counter on up to one target nontoken creature. It gains "When this creature
//! dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature
//! token with flying."
//! −3: Exile target nonland permanent.
//! −7: You get an emblem with "At the beginning of your upkeep, you may cast a legendary spell from
//! your hand, from your graveyard, or from among cards you own in exile without paying its mana
//! cost."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

/// "When this creature dies or is put into exile, return it to its owner's hand and create a 1/1
/// white Spirit creature token with flying."
const RETURN_AND_CREATE: &[Effect] = &[
    return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
    return_to_hand(Objects::TriggeredOnIn(Zone::Exile)),
    create_tokens(you(), &SPIRIT, 1),
];
const LEAVES: Trigger = Trigger::of(TriggerEvent::DiesOrExiled, Subject::This);
const GHOSTFORM: Ability = Ability::triggered(&LEAVES).effect(&sequence(RETURN_AND_CREATE));

/// "A legendary spell from your hand, from your graveyard, or from among cards you own in exile."
const YOUR_CARDS: Objects = Objects::And(
    &cards_in(Zone::Hand, &you(), Filter::Any),
    &Objects::And(
        &cards_in(Zone::Graveyard, &you(), Filter::Any),
        &Objects::All {
            zone: Zone::Exile,
            filter: Filter::Owned(&you()),
        },
    ),
);

pub static EMBLEM: CardDef = card(
    "Kaya the Inexorable Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may_cast_on(
            you(),
            YOUR_CARDS,
            &CastTerms::FREE.spells(&Filter::Supertypes(Supertypes::LEGENDARY)),
        )),
    ])],
);

pub static CARD: CardDef = Printed::KayaTheInexorable
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), nontoken()]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Ghostform, 1),
                modify(target(), &[Modification::grant(0)], Duration::Indefinite),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(TargetKind::Permanent, nonland()))
            .effect(&exile(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .grants(&[GHOSTFORM])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of_grant(0).joined(&[Join::And, Join::And]),
    ])
    .card()
    .creating(&[&SPIRIT, &EMBLEM]);
