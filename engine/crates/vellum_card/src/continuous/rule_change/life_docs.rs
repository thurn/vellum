//! The full rules of the variants of [`Governed`] about paying life for spells and
//! abilities, one section for each variant. The module holds no code: the variants' doc comments
//! link here so that the enum stays short.
//!
//! # `LifeForLess`
//!
//! "You may pay 2 life" for a spell that costs {U} less.
//!
//! "As an additional cost to cast blue permanent spells, you may pay 2 life. Those spells cost {U}
//! less to cast if you paid life this way. This effect reduces only the amount of blue mana you
//! pay.": for each spell a filter accepts, an additional cost ([CR 118.8]) that its caster may pay
//! once, and a reduction of its total cost by one symbol of the color if they do ([CR 601.2f]).
//! Two permanents that say it let a player pay twice. It is offered only while the cost has a
//! symbol of the color, a hybrid one with a half of it included, since it reduces nothing else.
//! The spell gets no Phyrexian symbol. The filter reads the face being cast. Made with
//! [`When::AsUsual`] for "you". The Defilers of Dominaria United say it.
//!
//! # `PayLifeForMana`
//!
//! "Any time you could activate a mana ability, you may pay 1 life. If you do, add {C}.": these
//! players may pay this much life for one mana of this color while they have priority and while they
//! pay a cost (see CR 117.1d), as often as they have the life. A payment is no activated ability: it
//! has no source, uses no stack, and nothing that stops or watches activations applies to it. A
//! resolving spell starts it for a turn, and it lasts whatever becomes of that spell (see CR
//! 611.2a). Made with [`When::AsUsual`]. Channel, of Yavimaya Bloomsage.
//!
//! # `PayLifeToCastOrActivate`
//!
//! "Players can't pay life to cast spells."
//!
//! "Players can't pay life to cast spells or to activate abilities that aren't mana abilities.":
//! with [`When::Never`], a spell or such an ability whose cost has the players pay life can't be
//! cast or activated ([CR 118.3]): "A player can't pay a cost without having the necessary
//! resources to pay it fully." An optional payment of life, such as for a Phyrexian symbol, isn't
//! offered. A cost of 0 life can still be paid (see CR 119.4b), and so can life for a mana ability,
//! for a special action or as something resolves. Karn's Sylex says it.
//!
//! # `ForbidManaLifeAndNonlandSacrifice`
//!
//! Life and nonland permanents can't pay costs.
//!
//! "Players can't pay life or sacrifice nonland permanents to cast spells or activate abilities.":
//! as [`Governed::PayLifeToCastOrActivate`], but for mana abilities too, and also for a cost that
//! sacrifices a permanent that isn't a land as the cost is paid. A land creature can be
//! sacrificed. Both can apply at once. Made with [`When::Never`]. Yasharn, Implacable Earth.
//!
//! # `ForbidLifeAndCreatureSacrifice`
//!
//! Life and creatures can't pay costs.
//!
//! "Players can't pay life or sacrifice creatures to cast spells or activate abilities.": as
//! [`Governed::ForbidManaLifeAndNonlandSacrifice`], but it forbids sacrificing a permanent that
//! is a creature as the cost is paid, so a noncreature artifact or a land that isn't a creature
//! can still be sacrificed. Made with [`When::Never`]. Angel of Jubilation.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
//! [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [`Governed::PayLifeToCastOrActivate`]: super::Governed::PayLifeToCastOrActivate
//! [`When::AsUsual`]: super::When::AsUsual
//! [`When::Never`]: super::When::Never

#[cfg(doc)]
use super::Governed;
