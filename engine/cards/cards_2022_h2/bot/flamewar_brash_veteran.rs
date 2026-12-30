// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamewar, Brash Veteran {1}{B}{R}
//! Legendary Artifact Creature — Robot, 3/2
//!
//! More Than Meets the Eye {B}{R} (You may cast this card converted for {B}{R}.)
//! Sacrifice another artifact: Put a +1/+1 counter on Flamewar and convert it. Activate only as a
//! sorcery.
//! {1}, Discard your hand: Put all exiled cards you own with intel counters on them into your hand.
//!
//! Flamewar, Streetwise Operative
//! Legendary Artifact — Vehicle, 2/1
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Menace, deathtouch
//! Whenever Flamewar deals combat damage to a player, exile that many cards from the top of your
//! library face down. Put an intel counter on each of them. Convert Flamewar.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{B}{R}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

/// "All exiled cards you own with intel counters on them": every one, whichever permanent put the
/// counter there.
const INTEL: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Intel),
    ]),
};

pub static CARD: CardDef = card_with_shape(
    Card::FlamewarBrashVeteran,
    PrintedShape::FlamewarBrashVeteran,
    &[
        Printed::FlamewarBrashVeteran
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::activated(Cost::of(
                    ManaCost::NONE,
                    &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
                ))
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    CONVERT,
                ]))
                .as_a_sorcery(),
                Ability::activated(Cost::of(mana("{1}"), &[CostPart::DiscardHand]))
                    .effect(&return_to_hand(INTEL)),
            ])
            .wordings(&[Wording::of(0)
                .joined(&[Join::And])
                .refers(&[(1, Reference::It)])]),
        Printed::FlamewarStreetwiseOperative
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::MENACE.union(Keywords::DEATHTOUCH))
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
                    Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                        top_of_library_amount(&you(), &Amount::Carried),
                    ))),
                    add_counters(those(), CounterKind::Intel, 1),
                    CONVERT,
                ])),
            ]),
    ],
);
