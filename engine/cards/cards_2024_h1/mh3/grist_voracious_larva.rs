// Generated from the card store by `just card header`: notes go below the end marker.
//! Grist, Voracious Larva {G}
//! Legendary Creature — Insect, 1/2
//!
//! Deathtouch
//! Whenever Grist or another creature you control enters, if it entered from your graveyard or you
//! cast it from your graveyard, you may pay {G}. If you do, exile Grist, then return it to the
//! battlefield transformed under its owner's control.
//!
//! Grist, the Plague Swarm
//! Legendary Planeswalker — Grist, loyalty 3
//!
//! +1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch
//! counter on the token if a black card was milled this way.
//! −2: Destroy target artifact or enchantment.
//! −6: For each creature card in your graveyard, create a token that's a copy of it, except it's a
//! 1/1 black and green Insect.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{ColorWords, Subject};

pub static INSECT: CardDef = Token::InsectTokenBg.card();

/// "Whenever Grist or another creature you control enters".
static ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[creature(), yours()])),
);

const MAKE_INSECT: Effect = create_tokens(you(), &INSECT, 1);

/// "Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch
/// counter on the token if a black card was milled this way." The cards are milled first, so that
/// the token is what the last instruction made when the counter is put on it.
static INSECT_AND_MILL: Effect = sequence(&[
    mill(you(), 2),
    if_else(
        Condition::Is(
            Objects::Matching(&those(), Filter::Colors(Colors::BLACK)),
            Filter::Any,
        ),
        &sequence(&[
            MAKE_INSECT,
            add_counters(those(), CounterKind::Deathtouch, 1),
        ]),
        &MAKE_INSECT,
    ),
]);

pub static CARD: CardDef = card_with_shape(
    Card::GristVoraciousLarva,
    PrintedShape::GristVoraciousLarva,
    &[
        Printed::GristVoraciousLarva
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::triggered(&ENTERS)
                .only_if(&Condition::EnteredOrCastFromYour(Zone::Graveyard))
                .effect(&sequence(&[
                    may_pay(you(), mana("{G}")),
                    if_then(
                        if_you_do(),
                        &sequence(&[exile(this()), return_transformed(those())]),
                    ),
                ]))]),
        Printed::GristThePlagueSwarm
            .abilities(&[
                Ability::loyalty(1).effect(&INSECT_AND_MILL),
                Ability::loyalty(-2)
                    .target(&TargetSpec::permanent(Filter::Types(
                        Types::ARTIFACT.union(Types::ENCHANTMENT),
                    )))
                    .effect(&destroy(target())),
                Ability::loyalty(-6).effect(&create_copy_except(
                    you(),
                    cards_in(Zone::Graveyard, &Players::You, creature()),
                    ExceptIx::new(0),
                )),
            ])
            .excepts(&[CopyException(&[
                CopyChange::PowerToughness(1, 1),
                CopyChange::Colors(ColorWords::new(Colors::BLACK.union(Colors::GREEN))),
                CopyChange::CreatureType(Subtype::Insect),
            ])]),
    ],
)
.creating(&[&INSECT]);
