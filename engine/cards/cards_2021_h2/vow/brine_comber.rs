// Generated from the card store by `just card header`: notes go below the end marker.
//! Brine Comber {1}{W}{U}
//! Creature — Spirit, 1/1
//!
//! Whenever this creature enters or becomes the target of an Aura spell, create a 1/1 white Spirit
//! creature token with flying.
//! Disturb {W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Brinebound Gift
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever this Aura enters or enchanted creature becomes the target of an Aura spell, create a
//! 1/1 white Spirit creature token with flying.
//! If this Aura would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Brine Comber // Brinebound Gift
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

/// "An Aura spell".
const AURA: Filter = Filter::Subtype(Subtype::Aura);

const ENTERS_OR_TARGETED: Trigger = Trigger::ENTERS.also(&Trigger::becomes_target_of_spell(
    vellum_card::Subject::This,
    &AURA,
));
const ENTERS_OR_HOST_TARGETED: Trigger = Trigger::ENTERS.also(&Trigger::becomes_target_of_spell(
    vellum_card::Subject::AttachedTo,
    &AURA,
));

pub static CARD: CardDef = card_with_shape(
    Card::BrineComber,
    PrintedShape::BrineComber,
    &[
        Printed::BrineComber
            .abilities(&[
                Ability::triggered(&ENTERS_OR_TARGETED).effect(&create_tokens(you(), &SPIRIT, 1)),
            ])
            .casting(&[CastingOption::Disturb(mana("{W}{U}"))]),
        Printed::BrineboundGift
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::triggered(&ENTERS_OR_HOST_TARGETED).effect(&create_tokens(
                    you(),
                    &SPIRIT,
                    1,
                )),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Brinebound Gift"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{W}{U}"))]),
    ],
)
.creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COMBER: &str = Card::BrineComber;
    const GIFT: &str = "Brinebound Gift";
    const STRENGTH: &str = Card::HolyStrength;
    const SPIRIT: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an Aura spell that targets Brine Comber makes a Spirit before it resolves")
            .interaction(&[STRENGTH])
            .hand(P0, &[STRENGTH])
            .battlefield(P0, &[COMBER, Card::Plains])
            .actions(&[
                ME.casts(STRENGTH),
                stack(2),
                Resolve,
                stack(1),
                ME.controls(SPIRIT, 1),
                Resolve,
                ME.pt(COMBER, 2, 3),
                ME.controls(SPIRIT, 1),
            ]),
        Scenario::new("a spell that is no Aura makes no Spirit as it targets Brine Comber")
            .hand(P0, &[Prop::Sorcery])
            .battlefield(P0, &[COMBER, Card::Plains])
            .actions(&[
                ME.casts(Prop::Sorcery),
                stack(1),
                Resolve,
                ME.controls(SPIRIT, 0),
            ]),
        Scenario::new("Brinebound Gift hears an opponent's Aura spell that targets its host")
            .interaction(&[STRENGTH])
            .graveyard(P0, &[COMBER])
            .battlefield(P0, &[Prop::Vanilla, Card::Plains, Card::Island])
            .hand(P1, &[STRENGTH])
            .battlefield(P1, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: COMBER,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Resolve,
                Resolve,
                ME.controls(GIFT, 1),
                ME.controls(SPIRIT, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(STRENGTH),
                THEM.targets(Prop::Vanilla),
                stack(2),
                Resolve,
                ME.controls(SPIRIT, 2),
            ]),
    ];
}
