package org.mage.test.vellum;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.function.Predicate;
import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import mage.ApprovingObject;
import mage.MageIdentifier;
import mage.MageItem;
import mage.MageObject;
import mage.Mana;
import mage.ObjectColor;
import mage.abilities.Ability;
import mage.abilities.ActivatedAbility;
import mage.abilities.OpeningHandAction;
import mage.abilities.SpellAbility;
import mage.abilities.TriggeredAbility;
import mage.abilities.common.EntersBattlefieldTriggeredAbility;
import mage.abilities.common.SagaAbility;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.costs.common.WaterbendXCost;
import mage.abilities.costs.mana.ManaCost;
import mage.abilities.effects.ContinuousRuleModifyingEffectImpl;
import mage.abilities.effects.common.CounterUnlessPaysEffect;
import mage.abilities.effects.mana.ManaEffect;
import mage.abilities.keyword.ChangelingAbility;
import mage.abilities.keyword.ConvokeAbility;
import mage.abilities.keyword.CraftAbility;
import mage.abilities.keyword.BandingAbility;
import mage.abilities.keyword.DoubleStrikeAbility;
import mage.abilities.keyword.ExhaustAbility;
import mage.abilities.keyword.DelveAbility;
import mage.abilities.keyword.DevoidAbility;
import mage.abilities.keyword.DevourAbility;
import mage.abilities.keyword.FirstStrikeAbility;
import mage.abilities.keyword.FlashAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.abilities.keyword.ForestwalkAbility;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.HexproofAbility;
import mage.abilities.keyword.HexproofFromBlackAbility;
import mage.abilities.keyword.HexproofFromBlueAbility;
import mage.abilities.keyword.HexproofFromGreenAbility;
import mage.abilities.keyword.HexproofFromInstantsAbility;
import mage.abilities.keyword.HexproofFromMonocoloredAbility;
import mage.abilities.keyword.HexproofFromMulticoloredAbility;
import mage.abilities.keyword.HexproofFromPlaneswalkersAbility;
import mage.abilities.keyword.HexproofFromRedAbility;
import mage.abilities.keyword.HexproofFromWhiteAbility;
import mage.abilities.keyword.IndestructibleAbility;
import mage.abilities.keyword.IslandwalkAbility;
import mage.abilities.keyword.LifelinkAbility;
import mage.abilities.keyword.DeathtouchAbility;
import mage.abilities.keyword.MenaceAbility;
import mage.abilities.keyword.ShadowAbility;
import mage.abilities.keyword.MountainwalkAbility;
import mage.abilities.keyword.PlainswalkAbility;
import mage.abilities.keyword.ProvokeAbility;
import mage.abilities.keyword.ProwessAbility;
import mage.abilities.keyword.ReachAbility;
import mage.abilities.keyword.ShroudAbility;
import mage.abilities.keyword.SquadAbility;
import mage.abilities.keyword.SwampwalkAbility;
import mage.abilities.keyword.TrampleAbility;
import mage.abilities.keyword.TrampleOverPlaneswalkersAbility;
import mage.abilities.keyword.VigilanceAbility;
import mage.abilities.keyword.DefenderAbility;
import mage.abilities.keyword.FearAbility;
import mage.abilities.keyword.HorsemanshipAbility;
import mage.abilities.keyword.IntimidateAbility;
import mage.abilities.keyword.SkulkAbility;
import mage.abilities.common.AsEntersBattlefieldAbility;
import mage.abilities.effects.common.DamageControllerEffect;
import mage.abilities.mana.ActivatedManaAbilityImpl;
import mage.cards.Card;
import mage.cards.Cards;
import mage.cards.DoubleFacedCard;
import mage.cards.TransformingDoubleFacedCard;
import mage.cards.repository.CardInfo;
import mage.cards.repository.CardRepository;
import mage.choices.Choice;
import mage.choices.ChoiceColor;
import mage.constants.AbilityType;
import mage.constants.Duration;
import mage.constants.EmptyNames;
import mage.constants.ManaType;
import mage.constants.MultiAmountType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.TurnPhase;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.counters.Counters;
import mage.filter.common.FilterControlledPermanent;
import mage.filter.predicate.mageobject.NamePredicate;
import mage.game.ExileZone;
import mage.game.Game;
import mage.game.PutToBattlefieldInfo;
import mage.game.combat.CombatGroup;
import mage.game.events.GameEvent;
import mage.game.permanent.Permanent;
import mage.game.permanent.PermanentCard;
import mage.game.permanent.PermanentToken;
import mage.game.stack.Spell;
import mage.game.stack.StackAbility;
import mage.game.stack.StackObject;
import mage.game.turn.Step;
import mage.player.ai.PossibleTargetsSelector;
import mage.players.Player;
import mage.target.Target;
import mage.target.TargetCard;
import mage.target.TargetPermanent;
import mage.target.TargetPlayer;
import mage.target.TargetSource;
import mage.target.TargetStackObject;
import mage.target.common.TargetDiscard;
import mage.target.common.TargetPermanentOrPlayer;
import mage.target.common.TargetCardInGraveyardBattlefieldOrStack;
import mage.target.common.TargetCardInYourGraveyard;
import mage.target.common.TargetOpponent;
import mage.target.common.TargetSpellOrPermanent;
import mage.target.targetadjustment.TargetsCountAdjuster;
import mage.target.targetadjustment.XTargetsCountAdjuster;
import mage.util.CardUtil;
import mage.utils.SystemUtil;
import mage.util.MultiAmountMessage;
import org.junit.Assert;
import org.mage.test.player.PlayerAction;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

/**
 * The base of the XMage tests `just oracle` generates from Vellum's scenarios (Vellum's
 * docs/engine-architecture.md, section 17.2): a pass-priority command, and the scenario
 * assertions XMage's own assert family does not state the same way. Each assertion reads the
 * live game, so a test runs it inside `runCode` at the turn and step where Vellum asserted it.
 * Written into the XMage checkout by tools/src/vellum_tools/xmage.py; do not edit it there.
 */
public abstract class VellumScenarioTest extends CardTestPlayerBase {

    /**
     * The seats of a game of other than two players or of the Commander format, on a generated
     * test method. `playerA` is the setup's active seat and the others follow in turn order.
     */
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    @java.lang.annotation.Target(java.lang.annotation.ElementType.METHOD)
    protected @interface Seats {
        int value();

        boolean commander() default false;
    }

    @org.junit.Rule
    public org.junit.rules.TestName testName = new org.junit.rules.TestName();

    protected TestPlayer playerC;
    protected TestPlayer playerD;
    protected TestPlayer playerE;
    protected TestPlayer playerF;

    @Override
    public void addCard(Zone zone, TestPlayer player, String command, int count, boolean tapped) {
        String name = command.split("@", 2)[0];
        if (!SystemUtil.parseSetAndCardNameCommand(name).get(0).isEmpty()) {
            // A literal card name can start with the same syntax as a set prefix.
            CardInfo literal = CardRepository.instance.findCard(name, true);
            if (literal != null) {
                command = literal.getSetCode() + CardUtil.TESTS_SET_CODE_DELIMETER + command;
            }
        }
        super.addCard(zone, player, command, count, tapped);
    }

    /** Places the back face of a transforming card and retains the underlying card. */
    protected void addTransformedCard(TestPlayer player, String frontName, String alias, boolean tapped) {
        CardInfo info = CardRepository.instance.findCard(frontName, true);
        Assert.assertNotNull("no card named " + frontName, info);
        Card card = info.createCard();
        Assert.assertTrue(frontName + " is not a transforming card", card instanceof TransformingDoubleFacedCard);
        TransformingDoubleFacedCard fullCard = (TransformingDoubleFacedCard) card;
        Card back = fullCard.getRightHalfCard();
        getBattlefieldCards(player).add(new PutToBattlefieldInfo(back, tapped));
        if (alias != null) {
            currentGame.getPlayers().values().forEach(owner -> ((TestPlayer) owner).addAlias(alias, back.getId()));
        }
        if (!fullCard.getLeftHalfCard().isPermanent()) {
            ((VellumTestPlayer) player).startingTransformed.add(fullCard);
        }
    }

    /** The names that effects of this scenario set, which no permanent has printed. */
    private final Set<String> namesSet = new HashSet<>();

    private static final String PASS = "vellum:pass";
    private static final String RESOLVE = "vellum:resolve";
    private static final String LEAVE_STACK = "leave the stack to XMage";
    private static final String STACK = "vellum:stack:";
    private static final String OPTIONAL = "vellum:optional:";
    private static final String OPTIONAL_TARGET_STOP = "vellum:optional-target-stop";
    private static final String REVEALED_TARGET = "vellum:revealed:";
    /** A discard of the named card, or of another where a random discard already took it. */
    private static final String OR_ANOTHER = "vellum:or-another:";
    /** A pick of a spell or ability on the stack that is no target, and with no name their end. */
    private static final String STACK_ENTRY = "vellum:stack-entry:";
    private static final String OWNED = "owned\t";
    private static final String MANA_COLOR = "vellum:manaColor:";
    private static final String DUNGEON_ROOM = "vellum:dungeonRoom:";
    private static final String DOOR = "vellum:door:";
    private static final String BRANCH = "vellum:branch:";
    private static final Pattern DOOR_QUESTION = Pattern.compile("(Unlock|Lock) the (left|right) door or .*");
    private static final String RETURN_OR_UNLOCK = "Return an enchantment card from your graveyard to your hand or unlock";
    private static final String TAP = "vellum:tap:";
    private static final String TAP_CHANGED_MANA = "vellum:tapChangedMana:";
    private static final String TAP_REFLECTED_MANA = "vellum:tapReflectedMana:";
    private static final String NORMAL_COST = "Cast with no";
    private static final String FREE_COST = "Cast without paying its mana cost";
    /** How XMage's label of a permission to cast a card for nothing begins (`MageIdentifier`). */
    private static final String FREE_PERMISSION = "Without paying manacost";

    protected void setDungeonRoomChoice(TestPlayer player, String room) {
        setChoice(player, DUNGEON_ROOM + room);
    }

    /** A door to "lock" or "unlock" (`change`), on the "left" or "right" of the Room `room`. */
    protected void setDoorChoice(TestPlayer player, String change, String side, String room) {
        setChoice(player, DOOR + change + "\t" + side + "\t" + room);
    }

    /** Which of two effects to do, the first numbered 0. */
    protected void setBranchChoice(TestPlayer player, int branch) {
        setChoice(player, BRANCH + branch);
    }

    protected void setManaColorChoice(TestPlayer player, int color) {
        setChoice(player, MANA_COLOR + color);
    }

    /** A cast command carries the cost answers and payment for that cast. */
    private static final class CastCommand extends PlayerAction {
        private String cost;
        private CastPayment payment;
        private Integer exileCount;

        CastCommand(PlayerAction cast) {
            super(cast.getActionName(), cast.getTurnNum(), cast.getStep(), cast.getAction());
        }
    }

    /** A cast or activation, with the colors of the mana in the pool that pay for it. */
    private static final class PoolCommand extends PlayerAction {
        private final PlayerAction paid;
        private final List<String> spent;

        PoolCommand(PlayerAction paid, String spent) {
            super(paid.getActionName(), paid.getTurnNum(), paid.getStep(), paid.getAction());
            this.paid = paid;
            this.spent = Arrays.asList(spent.split(","));
        }
    }

    private static final class RandomActivation extends PlayerAction {
        private final String target;

        RandomActivation(int turn, PhaseStep step, String selector, String target) {
            super("activate with a random target", turn, step, selector);
            this.target = target;
        }
    }

    protected static final class ManaTap {
        private final String name;
        private final String ability;
        private final String color;
        private final int amount;
        private final boolean choosesColor;

        ManaTap(String name, String ability, String color, int amount, boolean choosesColor) {
            this.name = name;
            this.ability = ability;
            this.color = color;
            this.amount = amount;
            this.choosesColor = choosesColor;
        }
    }

    protected static final class ObjectTap {
        private final String name;
        private final String color;

        ObjectTap(String name, String color) {
            this.name = name;
            this.color = color;
        }
    }

    private static final class CastPayment {
        private final String method;
        private final ManaTap[] sources;
        private final ObjectTap[] objects;

        CastPayment(String method, ManaTap[] sources, ObjectTap[] objects) {
            this.method = method;
            this.sources = sources;
            this.objects = objects;
        }
    }

    /** Mutable payment state for one attempt to cast a spell. */
    private static final class PaymentReplay {
        private final CastPayment script;
        private final Map<ManaType, Integer> mana = new EnumMap<>(ManaType.class);
        private boolean activated;
        private int nextObject;
        private int improviseMana;
        private ObjectTap convoker;
        private int choosingObjects;

        PaymentReplay(CastPayment script) {
            this.script = script;
        }

        boolean finished() {
            return (activated || script.sources.length == 0)
                    && nextObject == script.objects.length && improviseMana == 0;
        }
    }

    /**
     * A test player that also takes `passPriority`, `resolveTop` and `setOptionalChoice`. XMage runs a command
     * as soon as its player holds priority, so a command Vellum made after the other player's
     * spell resolved would otherwise run before that spell was cast. An optional choice answers a
     * question Vellum answered without asking, or did not ask, which XMage may or may not ask: it is used if the
     * question comes, and dropped at its player's first priority after the step where Vellum
     * answered it if not.
     */
    /** XMage's question whether a loop of the game is a draw. */
    private static final String INFINITE_LOOP = "Draw game because of infinite looping?";

    private static final class VellumTestPlayer extends TestPlayer {
        private final Set<UUID> declaredAttackers = new HashSet<>();
        private static final Pattern GENERIC_PAYMENT = Pattern.compile("Pay \\{([0-9]+)\\}\\?");
        private static final Pattern CREW_POWER = Pattern.compile("selected power (-?[0-9]+) of ([0-9]+)");
        private String castCost;
        private UUID freeCast;
        private Integer castExileCount;
        private boolean skipOpeningUntap;
        // The colors left to pay the cost of the mana ability being tapped.
        private final List<String> spending = new ArrayList<>();
        private PaymentReplay payment;
        private final List<TransformingDoubleFacedCard> startingTransformed = new ArrayList<>();
        private final Map<String, Integer> startingLore = new HashMap<>();
        private final Set<String> clearStartingPlusOneCounters = new HashSet<>();
        private final List<Map.Entry<UUID, String>> startingModes = new ArrayList<>();
        /** The counters each aliased setup permanent starts with, put on without an event. */
        private final Map<String, Map.Entry<CounterType, Integer>> startingCounters = new HashMap<>();
        /** Setup exiled card aliases linked to each aliased setup permanent before turn 1 SBAs. */
        private final Map<String, String[]> startingLinkedExile = new HashMap<>();
        /** Optional exile-zone key adjustments for {@link #startingLinkedExile} entries. */
        private final Map<String, int[]> startingLinkedExileOptions = new HashMap<>();

        /** XMage's own player, asked what the script leaves to XMage. */
        private final TestComputerPlayer computer;

        /** The scenario's set of names that effects set, filled after the players are made. */
        private final Set<String> namesSet;

        VellumTestPlayer(TestComputerPlayer computerPlayer, Set<String> namesSet) {
            super(computerPlayer);
            this.computer = computerPlayer;
            this.namesSet = namesSet;
        }

        VellumTestPlayer(final VellumTestPlayer player) {
            super(player);
            this.computer = player.computer;
            this.namesSet = player.namesSet;
            this.skipOpeningUntap = player.skipOpeningUntap;
        }

        @Override
        public VellumTestPlayer copy() {
            return new VellumTestPlayer(this);
        }

        /** A setup alias follows the permanent even when XMage lists its abilities in another order. */
        private boolean matchesSource(Game game, Ability ability, String selector, boolean trigger) {
            if (selector.startsWith("vellum_source_")) {
                UUID id = getAliasByName(selector);
                if (id == null) {
                    return false;
                }
                if (id.equals(ability.getSourceId())) {
                    return true;
                }
                Card card = game.getCard(id);
                return card instanceof DoubleFacedCard
                        && ((DoubleFacedCard) card).getLeftHalfCard().getId().equals(ability.getSourceId());
            }
            MageObject source = ability.getSourceObject(game);
            if (!trigger) {
                return hasObjectTargetNameOrAlias(source, selector);
            }
            // The trace names the card supplying the rule even if its copy kept another name.
            return source != null && (source.getName().equals(selector)
                    || (source.getCopyFrom() instanceof Card copied
                    && copied.getMainCard().getName().equals(selector)));
        }

        /** A replay can name the source before the tab when several abilities share a prefix. */
        @Override
        public boolean hasAbilityTargetNameOrAlias(Game game, Ability ability, String selector) {
            int separator = selector.indexOf('\t');
            if (separator < 0) {
                return super.hasAbilityTargetNameOrAlias(game, ability, selector);
            }
            if (selector.startsWith("Play ")) {
                Zone from = Zone.valueOf(selector.substring(separator + 1));
                return ability.getAbilityType() == AbilityType.PLAY_LAND
                        && game.getState().getZone(ability.getSourceId()) == from
                        && super.hasAbilityTargetNameOrAlias(game, ability, selector.substring(0, separator));
            }
            // A mana ability is tapped by `tapSource`, so "{T}:" alone names the other ability.
            return !ability.isManaAbility()
                    && matchesSource(game, ability, selector.substring(0, separator), false)
                    && super.hasAbilityTargetNameOrAlias(game, ability, selector.substring(separator + 1));
        }

        /**
         * A target on the stack named "source, tab, ability prefix" is the ability whose source has
         * that name. XMage matches a stack ability by its prefix alone, so with several abilities on
         * the stack the source tells them apart. Two abilities from one source match the same name,
         * which XMage would settle by taking either, so that fails the scenario.
         */
        @Override
        public boolean hasObjectTargetNameOrAlias(MageObject object, String nameOrAlias) {
            if (nameOrAlias != null && nameOrAlias.startsWith("permanent\t")) {
                if (!(object instanceof Permanent)) {
                    return false;
                }
                // Resolve the index in snapshot order, independently of the order of legal targets.
                String[] parts = nameOrAlias.split("\t", 4);
                Player controller = currentGame.getPlayers().values().stream()
                        .filter(player -> player.getName().equalsIgnoreCase(parts[1]))
                        .findFirst().orElseThrow(() -> new AssertionError("Unknown controller " + parts[1]));
                String name = parts[3].isEmpty() ? null : parts[3];
                MageObject chosen = snapshotObject(namesSet, controller, Zone.BATTLEFIELD, name, Integer.parseInt(parts[2]));
                return object.getId().equals(chosen.getId());
            }
            if (nameOrAlias != null && nameOrAlias.startsWith(OWNED)) {
                // A card named "owned, tab, owner, tab, name": two players' cards of one
                // name, which XMage offers in no fixed order.
                String[] parts = nameOrAlias.split("\t", 3);
                return object instanceof Card
                        && currentGame.getPlayer(((Card) object).getOwnerId()).getName().equalsIgnoreCase(parts[1])
                        && super.hasObjectTargetNameOrAlias(object, parts[2]);
            }
            int separator = nameOrAlias == null ? -1 : nameOrAlias.indexOf('\t');
            if (separator < 0 || !(object instanceof StackAbility)) {
                return super.hasObjectTargetNameOrAlias(object, nameOrAlias);
            }
            if (!matchesStackAbility((StackAbility) object, nameOrAlias, separator)) {
                return false;
            }
            long matching = currentGame.getStack().stream()
                    .filter(StackAbility.class::isInstance)
                    .filter(item -> matchesStackAbility((StackAbility) item, nameOrAlias, separator))
                    .count();
            Assert.assertEquals("stack abilities named " + nameOrAlias.replace('\t', ' '), 1, matching);
            return true;
        }

        private boolean matchesStackAbility(StackAbility ability, String selector, int separator) {
            MageObject source = ability.getSourceObject(currentGame);
            return source != null
                    && super.hasObjectTargetNameOrAlias(source, selector.substring(0, separator))
                    && super.hasObjectTargetNameOrAlias(ability, selector.substring(separator + 1));
        }

        /**
         * Asks `question` with the optional choices in the queue made ordinary ones, and makes
         * those it did not use optional again, as when XMage settles a choice of one card
         * itself. The leading optional choices that `fits` says this question cannot take wait
         * outside the queue while it is asked: their questions were settled unasked, as a
         * discard of the only card in a hand before a yes or no. An optional choice reads
         * `vellum:optional:<turn>:<step>:<choice>`, with the turn and step where Vellum answered it.
         */
        private <T> T withOptional(Predicate<String> fits, Supplier<T> question) {
            List<String> choices = getChoices();
            List<String> bypassed = new ArrayList<>();
            while (!choices.isEmpty() && choices.get(0).startsWith(OPTIONAL)
                    && !fits.test(optionalValue(choices.get(0)))) {
                bypassed.add(choices.remove(0));
            }
            // The question takes choices from the front, so each optional one is kept by its
            // distance from the end of the queue.
            Map<Integer, String> optional = new HashMap<>();
            int size = choices.size();
            for (int i = 0; i < size; i++) {
                String choice = choices.get(i);
                if (choice.startsWith(OPTIONAL)) {
                    optional.put(size - i, choice);
                    choices.set(i, optionalValue(choice));
                }
            }
            try {
                return question.get();
            } finally {
                int left = choices.size();
                for (Map.Entry<Integer, String> entry : optional.entrySet()) {
                    if (entry.getKey() <= left) {
                        choices.set(left - entry.getKey(), entry.getValue());
                    }
                }
                choices.addAll(0, bypassed);
            }
        }

        /** Whether the next queued choice fits, passing over optional ones that do not, as `withOptional` does. */
        private boolean queued(Predicate<String> fits) {
            for (String choice : getChoices()) {
                boolean optional = choice.startsWith(OPTIONAL);
                if (fits.test(optional ? optionalValue(choice) : choice)) {
                    return true;
                }
                if (!optional) {
                    return false;
                }
            }
            return false;
        }

        private static String optionalValue(String choice) {
            return choice.split(":", 5)[4];
        }

        /** Whether `name` names one of the objects or players `target` can choose. */
        private boolean selectable(String name, Outcome outcome, Target target, Ability source, Game game, Cards cards) {
            PossibleTargetsSelector selector = new PossibleTargetsSelector(
                    outcome, target, target.getAffectedAbilityControllerId(getId()), source, game);
            selector.findNewTargets(cards);
            for (MageItem item : selector.getAny()) {
                if (item instanceof MageObject && (name.startsWith(OWNED)
                        ? hasObjectTargetNameOrAlias((MageObject) item, name)
                        : ((MageObject) item).getName().equals(name))) {
                    return true;
                }
                if (item instanceof Player && ((Player) item).getName().equals(name)) {
                    return true;
                }
            }
            return false;
        }

        /** The hand-exile reduction asks for its own amount when there are eligible cards. */
        @Override
        public int getAmount(int min, int max, String message, Ability source, Game game) {
            if (castExileCount != null && message.startsWith("Choose how many ") && message.endsWith(" to exile")) {
                Assert.assertTrue("XMage cannot exile " + castExileCount + " cards for the cast",
                        min <= castExileCount && castExileCount <= max);
                return castExileCount;
            }
            return withOptional(
                    choice -> choice.startsWith("X=") && min < max,
                    () -> super.getAmount(min, max, message, source, game));
        }

        /**
         * XMage's check at the end of a test asks this of each player just before it counts the
         * player's unused choices. An optional choice whose question never came is dropped here
         * too, since a game that stops at the step Vellum answered it gives no later priority.
         */
        @Override
        public boolean isSkipAllNextChooseCommands() {
            getChoices().removeIf(choice -> choice.startsWith(OPTIONAL));
            return super.isSkipAllNextChooseCommands();
        }

        /** Whether an optional choice's question would have come by now. */
        private static boolean overdue(String choice, Game game) {
            if (!choice.startsWith(OPTIONAL)) {
                return false;
            }
            String[] parts = choice.split(":", 5);
            int turn = Integer.parseInt(parts[2]);
            int step = PhaseStep.valueOf(parts[3]).getIndex();
            return game.getTurnNum() > turn
                    || (game.getTurnNum() == turn && game.getTurnStepType().getIndex() > step);
        }

        /**
         * A choice from the queue, but with the queue empty, every candidate of a choice that
         * needs at least that many: Vellum answers a question with one answer without asking, and records
         * it in the scenario only where it asks. An Aura that a loop returns again and again
         * chooses what it enchants each time (CR 303.4f), more times than any queue holds.
         */
        @Override
        public boolean choose(Outcome outcome, Target target, Ability source, Game game, Map<String, Serializable> options) {
            if (payment != null && payment.choosingObjects > 0 && payment.script.method.equals("Delve")
                    && source != null && source.getAbilityType() == AbilityType.SPECIAL_MANA_PAYMENT) {
                String name = payment.script.objects[payment.nextObject].name;
                UUID selected = target.possibleTargets(getId(), source, game).stream()
                        .filter(id -> isNamed(game, id, name))
                        .findFirst().orElseThrow(() -> new AssertionError("no eligible " + name + " for delve"));
                target.add(selected, game);
                return true;
            }
            if (source != null && source.getEffects().stream()
                    .anyMatch(e -> e.getClass().getSimpleName().equals("GhostlyDancersEffect"))) {
                if (target instanceof TargetPermanent) {
                    return chooseRoomToUnlock(target, source, game);
                }
                // The card to return: with one enchantment card Vellum asks nothing.
                Set<UUID> cards = target.possibleTargets(getId(), source, game);
                if (cards.size() == 1) {
                    target.add(cards.iterator().next(), game);
                    return true;
                }
            }
            if (target.isNotTarget() && target instanceof TargetStackObject && source != null) {
                return chooseStackEntries(target, source, game);
            }
            if (target instanceof TargetDiscard && queuedStartsWith(OR_ANOTHER)) {
                String named = getChoices().get(0).substring(OR_ANOTHER.length());
                getChoices().set(0, selectable(named, outcome, target, source, game, null) ? named
                        : target.possibleTargets(getId(), source, game).stream()
                                .map(id -> game.getObject(id).getName()).sorted().findFirst().orElse(named));
            }
            // An optional choice left for a later question is no answer to this one.
            // Nor is a later question's answer, as a payment's no, where this one has no more
            // candidates than it must take, so that Vellum asked nothing.
            boolean unanswered = !queued(choice -> selectable(choice, outcome, target, source, game, null));
            if (unanswered && target.getMinNumberOfTargets() > 0) {
                Set<UUID> possible = target.possibleTargets(getId(), source, game);
                if (!possible.isEmpty()
                        && (possible.size() == 1 || possible.size() <= target.getMinNumberOfTargets())) {
                    possible.forEach(id -> target.add(id, game));
                    return true;
                }
            }
            if (unanswered && chooseTokenToAttachTo(target, source, game)) {
                return true;
            }
            if (chooseLiveSource(target, outcome, source, game)
                    || chooseFirstToken(target, source, game)) {
                return true;
            }
            if (crewed(target, game) && (getChoices().isEmpty()
                    || !selectable(getChoices().get(0), outcome, target, source, game, null))) {
                // Vellum stops asking once the crewing creatures have the power needed, where
                // XMage offers more: stop there.
                return false;
            }
            // Crew and saddle targets declare min 0, so a leftover optional skip must not fire
            // before enough power has been selected.
            boolean chosen = withOptional(
                    name -> name.equals(CHOICE_SKIP) && target.getMinNumberOfTargets() == 0
                            && (!isCrewOrSaddle(target) || crewed(target, game))
                            || selectable(name, outcome, target, source, game, null),
                    () -> super.choose(outcome, target, source, game, options));
            if (chosen && "to tap for waterbending".equals(target.getChooseHint())
                    && target.getTargets().size() == target.getMaxNumberOfTargets()
                    && queuedStartsWith(OPTIONAL) && optionalValue(getChoices().get(0)).equals(CHOICE_SKIP)) {
                // The whole cost was paid with permanents. No stop prompt follows, so
                // its optional answer must not cancel the next waterbend in this step.
                getChoices().remove(0);
            }
            return chosen;
        }

        /**
         * Picks any number of other spells and abilities on the stack, as Boltbender's ability has
         * its controller do. Each queued pick is {@link #STACK_ENTRY} and the name of a spell or of
         * the source of an ability, and one with no name ends the picks. With none queued Vellum
         * had nothing to ask, where XMage offers the resolving ability itself.
         */
        private boolean chooseStackEntries(Target target, Ability source, Game game) {
            while (queuedStartsWith(STACK_ENTRY)) {
                String name = getChoices().remove(0).substring(STACK_ENTRY.length());
                if (name.isEmpty()) {
                    break;
                }
                UUID entry = null;
                for (StackObject object : game.getStack()) {
                    MageObject named = object instanceof StackAbility
                            ? game.getObject(((StackAbility) object).getSourceId()) : object;
                    if (entry == null && !object.getId().equals(source.getId())
                            && !target.contains(object.getId())
                            && target.canTarget(getId(), object.getId(), source, game)
                            && named != null && named.getName().equals(name)) {
                        entry = object.getId();
                    }
                }
                if (entry == null) {
                    throw new AssertionError("no " + name + " on the stack to choose");
                }
                target.add(entry, game);
            }
            return !target.getTargets().isEmpty();
        }

        /**
         * Answers a choice of a source of damage (CR 609.7a) with the spell on the stack of the
         * queued name, or else the permanent of that name. XMage also offers every card in a
         * graveyard or in exile, such as the one Mourner's Shield exiled, and its test player takes
         * whichever same-named object sorts first by random ID. A queued name that neither has, such
         * as that of a source which has left its zone, is left to the test player.
         */
        private boolean chooseLiveSource(Target target, Outcome outcome, Ability source, Game game) {
            if (!(target.getOriginalTarget() instanceof TargetSource)) {
                return false;
            }
            return withOptional(name -> selectable(name, outcome, target, source, game, null), () -> {
                if (getChoices().isEmpty()) {
                    return false;
                }
                String name = getChoices().get(0);
                Set<UUID> possible = target.possibleTargets(getId(), source, game);
                UUID live = Stream.concat(
                                game.getStack().stream().filter(o -> o instanceof Spell).map(o -> (MageObject) o),
                                game.getBattlefield().getAllActivePermanents().stream().map(p -> (MageObject) p))
                        .filter(o -> possible.contains(o.getId()) && hasObjectTargetNameOrAlias(o, name))
                        .map(MageObject::getId)
                        .findFirst().orElse(null);
                if (live == null) {
                    return false;
                }
                target.add(live, game);
                getChoices().remove(0);
                return true;
            });
        }

        /**
         * Answers a choice of one permanent whose queued name several tokens have, as two Jace
         * tokens do, with the one created first, as Vellum's script does. XMage's test player
         * takes the first in an order of its own.
         */
        private boolean chooseFirstToken(Target target, Ability source, Game game) {
            if (!(target instanceof TargetPermanent) || target.getMaxNumberOfTargets() != 1
                    || getChoices().isEmpty()) {
                return false;
            }
            String name = getChoices().get(0);
            List<Permanent> named = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent)
                    .filter(p -> p != null && p.getName().equals(name))
                    .sorted(java.util.Comparator.comparingInt(Permanent::getCreateOrder))
                    .collect(java.util.stream.Collectors.toList());
            if (named.size() < 2 || !named.stream().allMatch(p -> p instanceof mage.game.permanent.PermanentToken)) {
                return false;
            }
            target.add(named.get(0).getId(), game);
            getChoices().remove(0);
            return true;
        }

        /**
         * Attaches an Equipment to the first of the tokens its own trigger made. XMage asks which
         * one where another effect doubled the token, and Vellum takes the first without asking.
         */
        private boolean chooseTokenToAttachTo(Target target, Ability source, Game game) {
            if (!"to attach to".equals(target.getChooseHint())) {
                return false;
            }
            Permanent first = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent)
                    .filter(p -> p instanceof mage.game.permanent.PermanentToken)
                    .min(java.util.Comparator.comparingInt(Permanent::getCreateOrder))
                    .orElse(null);
            if (first == null) {
                return false;
            }
            target.add(first.getId(), game);
            return true;
        }

        private static boolean isCrewOrSaddle(Target target) {
            String cost = target.getClass().getName();
            return cost.startsWith("mage.abilities.keyword.CrewCost")
                    || cost.startsWith("mage.abilities.keyword.SaddleCost");
        }

        private static boolean crewed(Target target, Game game) {
            if (!isCrewOrSaddle(target)) {
                return false;
            }
            Matcher power = CREW_POWER.matcher(target.getMessage(game));
            return power.find() && Integer.parseInt(power.group(1)) >= Integer.parseInt(power.group(2));
        }

        @Override
        public boolean choose(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            // "Chooses X cards from their hand", asked as X or more: Vellum's picks are exactly
            // X, and where every card must be taken it asks nothing.
            if (target.getMaxNumberOfTargets() == Integer.MAX_VALUE && target.getMinNumberOfTargets() > 0
                    && !cards.isEmpty() && cards.stream().allMatch(id -> game.getState().getZone(id) == Zone.HAND)) {
                if (cards.size() == target.getMinNumberOfTargets()) {
                    cards.forEach(id -> target.add(id, game));
                    return true;
                }
                if (getChoices().size() >= target.getMinNumberOfTargets()) {
                    while (target.getTargets().size() < target.getMinNumberOfTargets()) {
                        String name = getChoices().remove(0);
                        target.add(cards.stream()
                                .filter(id -> !target.getTargets().contains(id) && isNamed(game, id, name))
                                .findFirst().orElseThrow(() -> new AssertionError("no " + name + " to choose")), game);
                    }
                    return true;
                }
            }
            return withOptional(
                    name -> name.equals(CHOICE_SKIP) && target.getMinNumberOfTargets() == 0
                            && !target.possibleTargets(getId(), source, game, cards).isEmpty()
                            || selectable(name, outcome, target, source, game, cards),
                    () -> super.choose(outcome, cards, target, source, game));
        }

        /** Whether the permanent, or else the card, with `id` has that name. */
        private boolean isNamed(Game game, UUID id, String name) {
            Permanent permanent = game.getPermanent(id);
            return hasObjectTargetNameOrAlias(permanent == null ? game.getCard(id) : permanent, name);
        }

        @Override
        public boolean chooseTarget(Outcome outcome, Target target, Ability source, Game game) {
            // Order of Succession: Vellum takes a neighbor's only creature without asking.
            if (source != null && source.getEffects().stream()
                    .anyMatch(e -> e.getClass().getSimpleName().equals("OrderOfSuccessionEffect"))) {
                Set<UUID> creatures = target.possibleTargets(target.getAffectedAbilityControllerId(getId()), source, game);
                if (creatures.stream().map(id -> game.getObject(id).getName()).distinct().count() == 1) {
                    target.addTarget(creatures.iterator().next(), source, game);
                    return true;
                }
            }
            if (payment != null && payment.choosingObjects > 0 && source != null
                    && source.getAbilityType() == AbilityType.SPECIAL_MANA_PAYMENT) {
                for (int i = target.getTargets().size(); i < payment.choosingObjects; i++) {
                    String name = payment.script.objects[payment.nextObject + i].name;
                    UUID selected = target.possibleTargets(getId(), source, game).stream()
                            .filter(id -> !target.contains(id) && paymentTarget(game.getPermanent(id), name))
                            .findFirst().orElseThrow(() -> new AssertionError("no eligible " + name + " for " + payment.script.method));
                    target.addTarget(selected, source, game);
                }
                return true;
            }
            if (target.isNotTarget() && target.getOriginalTarget() instanceof TargetCardInYourGraveyard
                    && ((game.getTurnStepType() == null && source instanceof AsEntersBattlefieldAbility)
                        || target.possibleTargets(target.getAffectedAbilityControllerId(getId()), source, game).isEmpty())) {
                // A setup permanent has no exiled card. During the game, there may be no eligible card.
                return false;
            }
            if (target.isNotTarget() && target.getOriginalTarget() instanceof TargetOpponent
                    && (getTargets().isEmpty() || !getTargets().get(0).startsWith("targetPlayer="))) {
                // Vellum settles a choice of the only opponent without asking.
                Set<UUID> opponents = target.possibleTargets(target.getAffectedAbilityControllerId(getId()), source, game);
                if (opponents.size() == 1) {
                    target.addTarget(opponents.iterator().next(), source, game);
                    return true;
                }
            }
            if (target.isNotTarget() && target.getOriginalTarget() instanceof TargetPlayer
                    && target.getMinNumberOfTargets() == 2 && target.getTargets().isEmpty()) {
                // "Choose two players." XMage's test player takes one queued player for each
                // call, where a person picks both, and Vellum asks nothing of two players.
                Set<UUID> players = target.possibleTargets(getId(), source, game);
                if (players.size() == 2) {
                    players.forEach(id -> target.addTarget(id, source, game));
                    return true;
                }
                return super.chooseTarget(outcome, target, source, game)
                        && super.chooseTarget(outcome, target, source, game);
            }
            if (game.getTurnStepType() == null && target.getMinNumberOfTargets() == 0) {
                // A setup permanent that takes any number of cards as it enters took none, as
                // Vellum's setup records none. The queued targets are for the live game.
                return false;
            }
            if (!getTargets().isEmpty() && (target.getOriginalTarget() instanceof TargetSpellOrPermanent
                    || target.getOriginalTarget() instanceof TargetPermanentOrPlayer
                            && !getTargets().get(0).startsWith("targetPlayer="))) {
                // XMage's test player looks for a spell or permanent on the stack only, and for a
                // permanent or player takes any queued player before the next permanent. A
                // spell of that name is still its to find; otherwise the name is a permanent's.
                String name = getTargets().get(0);
                Set<UUID> possible = target.possibleTargets(getId(), source, game);
                boolean spell = game.getStack().stream()
                        .anyMatch(o -> possible.contains(o.getId()) && hasObjectTargetNameOrAlias(o, name));
                Permanent permanent = spell ? null : possible.stream()
                        .map(game::getPermanent)
                        .filter(p -> p != null && !target.contains(p.getId()) && hasObjectTargetNameOrAlias(p, name))
                        .findFirst().orElse(null);
                if (permanent != null) {
                    target.addTarget(permanent.getId(), source, game);
                    getTargets().remove(0);
                    return true;
                }
            }
            if (target.getOriginalTarget() instanceof TargetCardInGraveyardBattlefieldOrStack
                    && !getTargets().isEmpty()
                    && (source instanceof CraftAbility || getTargets().get(0).contains("^"))) {
                // The test player searches ahead in the target queue and takes materials
                // from one zone only. Read exactly the queued materials of this craft cost.
                for (String name : getTargets().remove(0).split("\\^")) {
                    UUID material = target.possibleTargets(getId(), source, game).stream()
                            .filter(id -> !target.contains(id) && isNamed(game, id, name))
                            .findFirst().orElseThrow(() -> new AssertionError("no material " + name));
                    target.addTarget(material, source, game);
                }
                return true;
            }
            if (getTargets().isEmpty() && target.getOriginalTarget() instanceof TargetPermanent
                    && !target.isNotTarget() && target.getMinNumberOfTargets() == 2
                    && target.getTargets().isEmpty() && !hasLegalTargetPair(target, source, game)) {
                // XMage can ask when two permanents are individually legal but cannot be chosen
                // together. Vellum never creates a decision for an impossible pair (CR 603.3d).
                return false;
            }
            if (target.getMinNumberOfTargets() == 0
                    && getTargets().isEmpty()
                    && target.possibleTargets(getId(), source, game).isEmpty()) {
                return false;
            }
            boolean chosen = super.chooseTarget(outcome, target, source, game);
            if (chosen && !getTargets().isEmpty() && getTargets().get(0).equals(OPTIONAL_TARGET_STOP)) {
                getTargets().remove(0);
                UUID controller = target.getAffectedAbilityControllerId(getId());
                if (!target.isChoiceCompleted(controller, source, game, null)) {
                    getTargets().add(0, TARGET_SKIP);
                }
            }
            return chosen;
        }

        private boolean hasLegalTargetPair(Target target, Ability source, Game game) {
            UUID controller = target.getAffectedAbilityControllerId(getId());
            Set<UUID> possible = target.possibleTargets(controller, source, game);
            for (UUID first : possible) {
                Target copy = target.copy();
                copy.add(first, game);
                if (possible.stream().anyMatch(id -> !id.equals(first)
                        && copy.canTarget(controller, id, source, game))) {
                    return true;
                }
            }
            return false;
        }

        private boolean paymentTarget(Permanent permanent, String name) {
            return hasObjectTargetNameOrAlias(permanent, EmptyNames.replaceTestCommandByObjectName(name));
        }

        /**
         * XMage's `TargetCardInLibrary.choose` still prompts `chooseTarget` when the library has
         * no matching cards (including when it is empty), where Vellum asks nothing.
         */
        @Override
        public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target, Ability source, Game game) {
            if (source == null && game.getTurnStepType() == null
                    && "card for opening hand action".equals(target.getTargetName())) {
                // The setup already reflects opening-hand decisions. XMage still needs a card
                // to consider before the test player can decline its pregame action.
                target.addTarget(cards.iterator().next(), null, game);
                return true;
            }
            if (game.getTurnStepType() == null
                    && "nonland card from an opponents hand".equals(target.getTargetName())) {
                // The permanent was already on the battlefield in Vellum's setup.
                // There is no chosen name to replay, so leave the live target queue alone.
                return false;
            }
            Set<UUID> possible = target.possibleTargets(target.getAffectedAbilityControllerId(getId()), source, game, cards);
            MageObject origin = source == null ? null : game.getObject(source.getSourceId());
            if (target.getZone() == Zone.LIBRARY && origin != null) {
                String prefix = REVEALED_TARGET + origin.getName() + "\t";
                if (queued(choice -> choice.startsWith(prefix))) {
                    return withOptional(choice -> choice.startsWith(prefix), () -> {
                        String name = getChoices().remove(0).substring(prefix.length());
                        UUID pick = possible.stream().filter(id -> isNamed(game, id, name)).findFirst()
                                .orElseThrow(() -> new AssertionError("no revealed card named " + name));
                        target.addTarget(pick, source, game);
                        return true;
                    });
                }
            }
            if (target instanceof mage.target.common.TargetCardInLibrary) {
                if (possible.isEmpty()) {
                    return false;
                }
                // XMage marks searches for a stated quality as optional (CR 701.23b).
                // Its test player only accepts TARGET_SKIP when the target count is a range.
                if (!target.isRequired() && !getTargets().isEmpty() && getTargets().get(0).equals(TARGET_SKIP)) {
                    getTargets().remove(0);
                    int found = target.getTargets().size();
                    target.setMinNumberOfTargets(found);
                    return found > 0;
                }
            }
            if (!getTargets().isEmpty() && getTargets().get(0).contains("^")
                    && takeRepeatedCardNames(target, source, game, possible)) {
                return true;
            }
            if (target.getMinNumberOfTargets() == 1 && possible.isEmpty()) {
                // A revealed set of cards can contain no card of the quality the effect asks for.
                return false;
            }
            if (target.getMinNumberOfTargets() == 1 && possible.size() == 1 && getTargets().isEmpty()) {
                target.addTarget(possible.iterator().next(), source, game);
                return true;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }

        /**
         * A card list can name multiple copies of a card. XMage's test player finds the same
         * copy for every name, so match each name to an unused card.
         */
        private boolean takeRepeatedCardNames(TargetCard target, Ability source, Game game, Set<UUID> possible) {
            List<String> names = Arrays.asList(getTargets().get(0).split("\\^"));
            if (names.size() > target.getMaxNumberOfTargets() || new HashSet<>(names).size() == names.size()) {
                return false;
            }
            List<UUID> selected = new ArrayList<>();
            for (String name : names) {
                UUID next = possible.stream()
                        .filter(id -> !selected.contains(id) && !target.contains(id) && isNamed(game, id, name))
                        .findFirst().orElse(null);
                if (next == null) {
                    return false;
                }
                selected.add(next);
            }
            selected.forEach(id -> target.addTarget(id, source, game));
            getTargets().remove(0);
            return true;
        }

        /**
         * Vellum can settle trigger order without asking, and XMage still asks when multiple
         * triggers are waiting. Preserve a queued choice that explicitly names one of them.
         */
        @Override
        public TriggeredAbility chooseTriggeredAbility(List<TriggeredAbility> abilities, Game game) {
            return withOptional(choice -> false, () -> chooseTriggeredAbilityInner(abilities, game));
        }

        private TriggeredAbility chooseTriggeredAbilityInner(List<TriggeredAbility> abilities, Game game) {
            List<String> choices = getChoices();
            String choice = choices.isEmpty() ? "" : choices.get(0);
            if (choice.startsWith("vellum-trigger\t")) {
                String[] selector = choice.split("\t", 4);
                boolean batched = selector[2].equals("batched");
                String expected = triggerRule(selector[3], batched);
                String sourceName = selector[1].toLowerCase(Locale.ROOT);
                String expectedThis = expected.replace(sourceName, "{this}")
                        .replace("this creature", "{this}");
                List<TriggeredAbility> matches = abilities.stream().filter(ability -> {
                    if (!matchesSource(game, ability, selector[1], true)) {
                        return false;
                    }
                    String rule = triggerRule(ability.toString(), batched);
                    if (selector[2].equals("paid")) {
                        return rule.contains(expected);
                    }
                    return rule.startsWith(expected)
                            || rule.replace("this creature", "{this}").startsWith(expectedThis);
                }).collect(Collectors.toList());
                Assert.assertFalse("No trigger matching " + choice + " among " + abilities,
                        matches.isEmpty());
                TriggeredAbility first = matches.get(0);
                // The script picks the first instance of a printed ability. One resolution can
                // trigger that ability more than once on the same source.
                Assert.assertTrue("Different trigger abilities match " + choice + " among " + abilities,
                        matches.stream().allMatch(ability ->
                                first.getSourceId().equals(ability.getSourceId())
                                && first.toString().equals(ability.toString())));
                choices.remove(0);
                return first;
            }
            // Prowess instances, or instances of one ability of one source that triggered more
            // than once at a time (two life gain events for "whenever you gain life"), are
            // alike: their order changes nothing, and Vellum does not ask it.
            TriggeredAbility one = abilities.isEmpty() ? null : abilities.get(0);
            boolean alike = one != null && abilities.stream().allMatch(ability ->
                    one.getSourceId().equals(ability.getSourceId())
                    && one.toString().equals(ability.toString()));
            // Vellum can stack matching provoke triggers from interchangeable attackers
            // without asking. XMage sees separate source IDs and asks which to stack first.
            boolean matchingProvoke = one instanceof ProvokeAbility
                    && one.getSourceObject(game) instanceof Permanent attacker
                    && abilities.stream().allMatch(ability ->
                            ability instanceof ProvokeAbility
                                    && ability.getSourceObject(game) instanceof Permanent source
                                    && source.getName().equals(attacker.getName())
                                    && one.toString().equals(ability.toString()));
            // The same ability of identically named permanents (two Sagas' first chapters, or two
            // copies of the same cipher card whose rule embeds each card's log tag and id): either
            // order does the same, and Vellum does not ask it.
            String oneRule = one == null ? "" : one.getRule().replaceAll("<[^>]+>| \\[[0-9a-f]+\\]", "");
            alike = alike || one != null && one.getSourceObject(game) != null
                    && abilities.stream().allMatch(ability ->
                            ability.getSourceObject(game) != null
                                    && ability.getSourceObject(game).getName()
                                            .equals(one.getSourceObject(game).getName())
                                    && ability.getRule().replaceAll("<[^>]+>| \\[[0-9a-f]+\\]", "")
                                            .equals(oneRule));
            if (!abilities.isEmpty()
                    && (alike || matchingProvoke || matchingSquadCopies(one, abilities, game)
                            || abilities.stream().allMatch(ProwessAbility.class::isInstance))) {
                boolean namesTrigger = !choice.isEmpty() && abilities.stream().anyMatch(ability ->
                        ability.toString().startsWith(choice)
                                || ability.getSourceObject(game).getName().startsWith(choice));
                if (!namesTrigger) {
                    return abilities.get(0);
                }
            }
            List<TriggeredAbility> bySource = choice.isEmpty() ? List.of() : abilities.stream()
                    .filter(ability -> {
                        MageObject source = ability.getSourceObject(game);
                        return source != null && source.getName().equals(choice);
                    })
                    .collect(Collectors.toList());
            if (bySource.size() == 1) {
                choices.remove(0);
                return bySource.get(0);
            }
            return super.chooseTriggeredAbility(abilities, game);
        }

        private boolean matchingSquadCopies(TriggeredAbility first, List<TriggeredAbility> abilities, Game game) {
            // When Squad creates multiple copies at once, Vellum can stack their identical
            // enters triggers without asking. XMage sees separate source IDs for the copies.
            if (!(first instanceof EntersBattlefieldTriggeredAbility)
                    || !(first.getSourceObject(game) instanceof PermanentToken token)
                    || token.getCopyFrom() == null
                    || !token.getCopyFrom().getAbilities().containsClass(SquadAbility.class)) {
                return false;
            }
            UUID original = token.getCopyFrom().getId();
            return abilities.stream().allMatch(ability ->
                    ability.getClass() == first.getClass()
                            && ability.toString().equals(first.toString())
                            && ability.getSourceObject(game) instanceof PermanentToken copy
                            && copy.getCreateOrder() == token.getCreateOrder()
                            && copy.getCopyFrom() != null
                            && copy.getCopyFrom().getId().equals(original));
        }

        private String triggerRule(String text, boolean batched) {
            // An ability word or a flavor word before the trigger, "<i>Three Autostubs</i> &mdash;
            // Whenever", is left out.
            String lower = text.toLowerCase(Locale.ROOT)
                    .replaceFirst("^<i>[^<]+</i> (?:&mdash;|—) (?=(?:when|whenever|at) )", "");
            return batched ? lower.strip().replaceAll("\\s+", " ").replaceFirst("^whenever ", "when ")
                    : lower;
        }

        /** XMage can ask for one mana with either a color choice or a distribution. */
        private int queuedManaColorIndex() {
            List<String> choices = getChoices();
            int index = 0;
            while (index < choices.size() && choices.get(index).startsWith(OPTIONAL)) {
                index++;
            }
            if (index >= choices.size() || !choices.get(index).startsWith(MANA_COLOR)) {
                return -1;
            }
            return index;
        }

        @Override
        public List<Integer> getMultiAmountWithIndividualConstraints(Outcome outcome,
                List<MultiAmountMessage> messages, int totalMin, int totalMax, MultiAmountType type, Game game) {
            int colorIndex = type == MultiAmountType.MANA ? queuedManaColorIndex() : -1;
            if (colorIndex >= 0) {
                int color = Integer.parseInt(getChoices().get(colorIndex).substring(MANA_COLOR.length()));
                String symbol = Arrays.asList("W", "U", "B", "R", "G").get(color);
                List<String> amounts = messages.stream()
                        .map(message -> message.message.equals(symbol) ? "X=1" : "X=0")
                        .collect(Collectors.toList());
                getChoices().remove(colorIndex);
                getChoices().addAll(colorIndex, amounts);
            }
            if (type.getHeader().startsWith("Assign combat damage")
                    && (getChoices().isEmpty() || !getChoices().get(0).startsWith("X="))) {
                // Vellum assigns combat damage among blockers without asking here.
                return computer.getMultiAmountWithIndividualConstraints(
                        outcome, messages, totalMin, totalMax, type, game);
            }
            return super.getMultiAmountWithIndividualConstraints(outcome, messages, totalMin, totalMax, type, game);
        }

        /** Whether the next queued choice answers `choice`. */
        private boolean queuedAnswers(Choice choice) {
            return queued(next -> choice.isKeyChoice()
                    ? choice.getKeyChoices().containsKey(next) || choice.getKeyChoices().containsValue(next)
                    : choice.getChoices().contains(next));
        }

        @Override
        public boolean choose(Outcome outcome, Choice choice, Game game) {
            // Some of XMage's choices have no message, such as Fertile Imagination's card type.
            String message = choice.getMessage() == null ? "" : choice.getMessage();
            if (game.getTurnStepType() == null && "Choose counter type".equals(message)) {
                // The fixture supplies the counters on a setup permanent directly.
                return false;
            }
            // XMage asks how much of a reduction of "up to" some generic mana to take, where
            // Vellum always takes all of it.
            if (message.startsWith("Reduce cost of ")) {
                choice.setChoice(choice.getChoices().stream()
                        .max(java.util.Comparator.comparingInt(Integer::parseInt)).get());
                return true;
            }
            // "Choose left or right" (Aminatou, the Fateshifter), and "+1/-1 or -1/+1" (Shorecrasher
            // Elemental), named in the order the card says them.
            if ((message.equals("Choose left or right") || message.equals("Select how to boost"))
                    && queuedStartsWith(BRANCH)) {
                choice.setChoice(List.copyOf(choice.getChoices()).get(takeBranch()));
                return true;
            }
            // With one opponent left both directions name them, and Vellum asks neither.
            if (message.equals("Choose left or right")
                    && game.getPlayers().values().stream().filter(Player::isInGame).count() == 2) {
                choice.setChoice(List.copyOf(choice.getChoices()).get(0));
                return true;
            }
            int manaColorIndex = choice.isManaColorChoice() ? queuedManaColorIndex() : -1;
            int manaColor = manaColorIndex >= 0
                    ? Integer.parseInt(getChoices().get(manaColorIndex).substring(MANA_COLOR.length()))
                    : -1;
            if (manaColor >= 0) {
                String color = ChoiceColor.getBaseColors().get(manaColor);
                boolean offered = choice.isKeyChoice() ? choice.getKeyChoices().containsKey(color)
                        : choice.getChoices().contains(color);
                if (offered || choice instanceof ChoiceColor) {
                    getChoices().set(manaColorIndex, color);
                }
            }
            if (payment != null && payment.convoker != null
                    && message.startsWith("Choose mana color to reduce from ")) {
                String color = payment.convoker.color;
                Assert.assertTrue("no recorded convoke color among " + choice.getChoices(),
                        color != null && choice.getChoices().contains(color));
                choice.setChoice(color, false);
                return true;
            }
            if ((castCost != null || !queuedAnswers(choice)) && choice.isKeyChoice()
                    && (message.equals("You may choose an alternative cost")
                        || message.equals("Choose an alternative cost"))) {
                String wanted = castCost == null ? NORMAL_COST : castCost;
                for (Map.Entry<String, String> item : choice.getKeyChoices().entrySet()) {
                    if (item.getValue().startsWith(wanted)) {
                        castCost = null;
                        choice.setChoiceByKey(item.getKey(), false);
                        return true;
                    }
                }
                if (castCost != null) {
                    Assert.fail("Cast cost " + wanted + " is missing from " + choice.getKeyChoices().values());
                }
            }
            // Two effects let the player cast the card, one of them without paying its mana cost, as
            // Court of Locthwain's do. The recorded cast says which of them it is by.
            if (message.equals("Choose the permitting object") && choice.isKeyChoice()
                    && !queuedAnswers(choice)) {
                boolean free = FREE_COST.equals(castCost);
                List<String> keys = choice.getKeyChoices().entrySet().stream()
                        .filter(item -> item.getValue().startsWith(FREE_PERMISSION) == free)
                        .map(Map.Entry::getKey).toList();
                // Vellum asks nothing where the permissions are alike, as those of two copies of one
                // card are, which XMage's labels tell apart by the id in brackets alone.
                boolean alike = choice.getKeyChoices().values().stream()
                        .map(label -> label.replaceAll("\\[[0-9a-f]+\\]", "")).distinct().count() == 1;
                if (!keys.isEmpty() && (alike || keys.size() < choice.getKeyChoices().size())) {
                    choice.setChoiceByKey(keys.get(0), false);
                    return true;
                }
            }
            if ((choice.isManaColorChoice() || "Pick a mana type".equals(message))
                    && manaColor < 0 && !queuedAnswers(choice)
                    && (outcome == Outcome.PutManaInPool || !queued(CHOICE_SKIP::equals))) {
                // A source XMage chose to pay with asks a color the script does not know:
                // XMage picks the one the cost needs, as in any payment left to it. A color
                // chosen as a permanent enters is no such question: the setup skips it.
                boolean strict = getStrictChooseMode();
                setChooseStrictMode(false);
                try {
                    return computer.choose(outcome, choice, game);
                } finally {
                    setChooseStrictMode(strict);
                }
            }
            // An optional choice left from an earlier question that XMage did not ask (a reorder
            // of identical cards) waits outside the queue unless this question can take it.
            return withOptional(
                    name -> choice.isKeyChoice()
                            ? choice.getKeyChoices().containsKey(name) || choice.getKeyChoices().containsValue(name)
                            : choice.getChoices().contains(name),
                    () -> super.choose(outcome, choice, game));
        }

        /**
         * Dice and coins come up as the script says even while a player is not strict, as every
         * player is once `leaveStackUnscripted` has run: XMage then rolls at random and leaves the
         * scripted result unused.
         */
        @Override
        public List<Integer> rollDice(Outcome outcome, Ability source, Game game, int sides, int dice, int ignoreLowest) {
            return withScriptedChance(() -> super.rollDice(outcome, source, game, sides, dice, ignoreLowest));
        }

        @Override
        public boolean flipCoin(Ability source, Game game, boolean winnable) {
            return withScriptedChance(() -> super.flipCoin(source, game, winnable));
        }

        @Override
        public List<Boolean> flipCoins(Ability source, Game game, int amount, boolean winnable) {
            return withScriptedChance(() -> super.flipCoins(source, game, amount, winnable));
        }

        /** Runs a roll or a flip in strict mode if a scripted result is this player's next answer. */
        private <T> T withScriptedChance(Supplier<T> chance) {
            List<String> choices = getChoices();
            String next = choices.isEmpty() ? "" : choices.get(0);
            boolean scripted = next.startsWith(DIE_ROLL)
                    || next.equals(FLIPCOIN_RESULT_TRUE) || next.equals(FLIPCOIN_RESULT_FALSE);
            boolean strict = getStrictChooseMode();
            setChooseStrictMode(strict || scripted);
            try {
                return chance.get();
            } finally {
                setChooseStrictMode(strict);
            }
        }

        /**
         * Which of several replacement effects applies first (CR 616.1). Vellum names the card
         * whose effect it chose, which the queue answers as XMage does. It asks nothing where
         * XMage still may: among effects of identically named sources, which do the same, and
         * between an optional effect that works from a graveyard (dredge) and the others, where
         * it asks only the yes or no to the optional effect, which XMage asks again after this
         * (`chooseUse`). A yes applies that effect; a no applies one of the others first, and
         * is used up here.
         */
        @Override
        public int chooseReplacementEffect(Map<String, String> effectsMap, Map<String, MageObject> objectsMap, Game game) {
            List<String> choices = getChoices();
            String next = choices.isEmpty() ? null : choices.get(0);
            boolean named = next != null && effectsMap.values().stream().anyMatch(text -> text.startsWith(next));
            if (effectsMap.size() > 1 && !named) {
                List<String> keys = new ArrayList<>(effectsMap.keySet());
                long sources = keys.stream()
                        .map(key -> {
                            MageObject source = objectsMap.get(key);
                            return source == null ? key : source.getName();
                        })
                        .distinct().count();
                if (sources == 1 || effectsMap.values().stream().allMatch(
                        text -> text.endsWith(" enters tapped.") || text.endsWith(" enter tapped."))) {
                    return 0;
                }
                if (game.getTurnStepType() == null
                        || effectsMap.values().stream().noneMatch(text -> text.contains("untapped"))) {
                    // Apply a battlefield-wide tap effect before the card's own replacement, so
                    // that a queued color stays for that card. In the live game Vellum asks no
                    // order either: only an effect that untaps makes it matter.
                    for (int i = 0; i < keys.size(); i++) {
                        String rule = effectsMap.get(keys.get(i));
                        if (rule.endsWith(" enter tapped") || rule.endsWith(" enter tapped.")) {
                            return i;
                        }
                    }
                }
                // The order of two effects that both only tap an entering land changes
                // nothing, and Vellum does not ask it.
                for (int i = 0; i < keys.size(); i++) {
                    if (effectsMap.get(keys.get(i)).contains("nonbasic lands enter tapped")) {
                        return i;
                    }
                }
                if ("Yes".equals(next) || "No".equals(next)) {
                    for (int i = 0; i < keys.size(); i++) {
                        MageObject source = objectsMap.get(keys.get(i));
                        boolean graveyard = source != null && game.getState().getZone(source.getId()) == Zone.GRAVEYARD;
                        if (graveyard == "Yes".equals(next)) {
                            if (!graveyard) {
                                choices.remove(0);
                            }
                            return i;
                        }
                    }
                }
                // Preventing all damage always yields 0 regardless of damage multipliers, so
                // Vellum asks no order when a prevent-all effect competes with one.
                for (int i = 0; i < keys.size(); i++) {
                    if (effectsMap.get(keys.get(i)).toLowerCase(Locale.ROOT).contains("prevent all")) {
                        return i;
                    }
                }
                // XMage records a shield counter replacement with a null source object and generic
                // text ("remove a shield counter from it instead"). Vellum names the shielded
                // permanent itself.
                if (next != null && game.getBattlefield().getAllActivePermanents().stream()
                        .anyMatch(p -> p.getName().equals(next) && p.getCounters(game).getCount(CounterType.SHIELD) > 0)) {
                    for (int i = 0; i < keys.size(); i++) {
                        if (effectsMap.get(keys.get(i)).toLowerCase(Locale.ROOT).contains("remove a shield counter")) {
                            choices.remove(0);
                            return i;
                        }
                    }
                }
            }
            return super.chooseReplacementEffect(effectsMap, objectsMap, game);
        }

        /** More questions than any scenario leaves unanswered, so XMage is asking in a loop. */
        private static final int MOST_UNSCRIPTED_NOS = 10_000;
        private int unscriptedNos;

        /**
         * A yes or no from the queue, but for XMage's question whether a loop it found is a
         * draw (`GameImpl.checkInfiniteLoop`), always yes: in the rules a loop of mandatory
         * actions is a draw with no player asked (CR 104.4b), and Vellum asks nothing.
         */
        @Override
        public boolean chooseUse(Outcome outcome, String message, String secondMessage, String trueText,
                String falseText, Ability source, Game game) {
            if (!getChoices().isEmpty() && getChoices().get(0).startsWith(DUNGEON_ROOM)
                    && message != null && message.startsWith("Choose which room to go to in")) {
                String room = getChoices().remove(0).substring(DUNGEON_ROOM.length());
                Assert.assertTrue("room " + room + " among " + trueText + " and " + falseText,
                        room.equals(trueText) || room.equals(falseText));
                return room.equals(trueText);
            }
            if (message != null && DOOR_QUESTION.matcher(message).matches()) {
                return chooseDoor(message, trueText, falseText);
            }
            if (message != null && message.startsWith(RETURN_OR_UNLOCK)) {
                return chooseReturn(game);
            }
            if (message != null && queuedStartsWith(BRANCH)) {
                // "Fame or fortune" (Seize the Spotlight), yes for the first.
                if (message.startsWith("Choose fame ")) {
                    return takeBranch() == 0;
                }
                // "You may have that player lose that much life. If you don't, ..." (Choice of
                // Damnations), yes for the first.
                if (message.startsWith("Shall ") && message.endsWith(" life?")) {
                    return takeBranch() == 0;
                }
                // "+1/-1 or -1/+1" (Endling), yes for the first.
                if (message.equals("Give +1/-1 or -1/+1?")) {
                    return takeBranch() == 0;
                }
                // "All lands or all creatures" (Catastrophe), yes for the first.
                if (message.equals("Destroy all lands? (otherwise all creatures are destroyed)")) {
                    return takeBranch() == 0;
                }
                // "Face up or face down" (Deathmist Raptor), yes for the second.
                if (message.endsWith(" face down to battlefield (otherwise face up)?")) {
                    return takeBranch() == 1;
                }
            }
            if ("Exile a card in your hand or a permanent you control?".equals(message)) {
                // Vellum picks the object directly, preferring the hand if both zones have that name.
                // Use the choice to answer XMage's earlier zone question without taking it off the queue.
                Predicate<String> hand = name -> getHand().getCards(game).stream()
                        .anyMatch(card -> hasObjectTargetNameOrAlias(card, name));
                Predicate<String> offered = hand.or(name -> game.getBattlefield().getAllActivePermanents(getId())
                        .stream().anyMatch(permanent -> hasObjectTargetNameOrAlias(permanent, name)));
                if (queued(offered)) {
                    return withOptional(offered, () -> hand.test(getChoices().get(0)));
                }
            }
            if (INFINITE_LOOP.equals(message)) {
                return true;
            }
            if (message.startsWith("You got control of ")
                    && message.endsWith("Use switch hands button to view opponent's hand.")) {
                // XMage's UI-only notice when gaining control of a searching player; acknowledge
                // without consuming a scripted choice.
                return true;
            }
            if (game.getTurnStepType() == null
                    && (source instanceof OpeningHandAction || source instanceof DevourAbility
                        || (message != null && message.endsWith(" becomes tapped)")))) {
                // Opening hands and setup permanents already reflect pregame and entry choices.
                // An XMage setup replacement must leave the first live choice in the queue, as
                // Fortified Village's "reveal or enter tapped" does. `untapAtStart` puts the
                // permanent where the scenario has it.
                return false;
            }
            if (source != null && source.getModes().size() > 1
                    && source.getEffects().stream().anyMatch(CounterUnlessPaysEffect.class::isInstance)) {
                // XMage prompts for this mode even if the target's controller has no way to
                // pay the generic cost. Vellum skips that choice, so leave the queue alone.
                Matcher generic = GENERIC_PAYMENT.matcher(message);
                if (generic.matches()) {
                    int cost = Integer.parseInt(generic.group(1));
                    if (cost > 0 && getManaAvailable(game).stream().noneMatch(mana -> mana.count() >= cost)) {
                        return false;
                    }
                }
            }
            if (outcome == Outcome.PlayForFree && message.startsWith("Cast another nonland card exiled with ")) {
                Permanent permanent = game.getPermanentOrLKIBattlefield(source.getSourceId());
                if (permanent != null) {
                    UUID exileId = CardUtil.getExileZoneId(game, permanent.getId(), permanent.getZoneChangeCounter(game));
                    ExileZone linkedExile = game.getExile().getExileZone(exileId);
                    // XMage asks even when the only linked card is the spell it just exiled.
                    // Vellum has no offer to script in that case. Leave the next queued choice alone.
                    if (linkedExile != null && linkedExile.size() == 1) {
                        return false;
                    }
                }
            }
            Predicate<String> yesOrNo = answer -> answer.equals("Yes") || answer.equals("No");
            if (!queued(yesOrNo)) {
                // Vellum asks no yes or no where the player cannot pay or has nothing to
                // choose (CR 118.3), where XMage asks anyway. The scenario's assertions catch
                // a Vellum that did the thing without asking.
                // Some of XMage's effects ask again until they hear a yes (Spellskite's).
                unscriptedNos++;
                Assert.assertTrue("XMage asks without end: " + message, unscriptedNos < MOST_UNSCRIPTED_NOS);
                return false;
            }
            return withOptional(
                    yesOrNo,
                    () -> super.chooseUse(outcome, message, secondMessage, trueText, falseText, source, game));
        }

        /** The place of the effect that {@link #setBranchChoice} queued, taken off the queue. */
        private int takeBranch() {
            return Integer.parseInt(getChoices().remove(0).substring(BRANCH.length()));
        }

        private boolean queuedStartsWith(String prefix) {
            return !getChoices().isEmpty() && getChoices().get(0).startsWith(prefix);
        }

        /**
         * XMage's question of a left or a right door, yes for the left one, whether it locks or
         * unlocks: "Left" and "Right", or each with the change ("Lock left", "Unlock right").
         * Vellum asks wherever XMage does, since each of these leaves two changes to choose from.
         */
        private boolean chooseDoor(String message, String trueText, String falseText) {
            Assert.assertTrue("no door scripted for: " + message, queuedStartsWith(DOOR));
            String[] door = getChoices().remove(0).substring(DOOR.length()).split("\t", 3);
            String side = door[1];
            String change = door[0] + " " + side;
            if (trueText.equalsIgnoreCase(side) || trueText.equalsIgnoreCase(change)) {
                return true;
            }
            Assert.assertTrue(change + " among " + trueText + " and " + falseText,
                    falseText.equalsIgnoreCase(side) || falseText.equalsIgnoreCase(change));
            return false;
        }

        /**
         * XMage asks "return an enchantment" (yes) or "unlock a room" even where only one can be
         * done, and Vellum asks only where both can.
         */
        private boolean chooseReturn(Game game) {
            boolean returns = getGraveyard().count(mage.filter.StaticFilters.FILTER_CARD_ENCHANTMENT, game) > 0;
            boolean unlocks = game.getBattlefield().getAllActivePermanents(getId()).stream()
                    .anyMatch(p -> p.hasSubtype(mage.constants.SubType.ROOM, game) && lockedDoors(p) > 0);
            if (returns && unlocks) {
                Assert.assertTrue("no effect scripted to return a card or unlock a door", queuedStartsWith(BRANCH));
                return takeBranch() == 0;
            }
            return returns;
        }

        private int lockedDoors(Permanent room) {
            return (room.isLeftDoorUnlocked() ? 0 : 1) + (room.isRightDoorUnlocked() ? 0 : 1);
        }

        /**
         * The Room whose door XMage unlocks, chosen but not targeted, among all its controller's
         * Rooms. With one locked door in all Vellum asks nothing, and that is its Room. Otherwise
         * the queued door names it, and stays queued where XMage then asks which door.
         */
        private boolean chooseRoomToUnlock(Target target, Ability source, Game game) {
            List<Permanent> locked = target.possibleTargets(getId(), source, game).stream()
                    .map(game::getPermanent)
                    .filter(p -> p != null && lockedDoors(p) > 0)
                    .collect(Collectors.toList());
            if (locked.isEmpty()) {
                return false;
            }
            Permanent room = locked.get(0);
            if (locked.size() > 1 || lockedDoors(room) > 1) {
                Assert.assertTrue("no door scripted to unlock", queuedStartsWith(DOOR));
                String[] door = getChoices().get(0).substring(DOOR.length()).split("\t", 3);
                room = locked.stream()
                        .filter(p -> named(p, door[2], namesSet)
                                && !(door[1].equals("left") ? p.isLeftDoorUnlocked() : p.isRightDoorUnlocked()))
                        .findFirst()
                        .orElseThrow(() -> new AssertionError("no locked " + door[1] + " door of " + door[2]));
                if (lockedDoors(room) == 1) {
                    getChoices().remove(0);
                }
            }
            target.add(room.getId(), game);
            return true;
        }

        /** A choice XMage settled silently can still precede the scripted X in the queue. */
        @Override
        public int announceX(int min, int max, String message, Game game, Ability source, boolean isManaPay) {
            return withOptional(answer -> answer.startsWith("X=") && min < max,
                    () -> super.announceX(min, max, message, game, source, isManaPay));
        }

        @Override
        public boolean playMana(Ability ability, ManaCost unpaid, String promptText, Game game) {
            // A refusal cancels the payment, which XMage's automatic payment would never ask.
            if (!getChoices().isEmpty() && MANA_CANCEL.equals(getChoices().get(0))) {
                getChoices().remove(0);
                return false;
            }
            if (payment != null && !payment.activated) {
                payment.activated = true;
                for (ManaTap source : payment.script.sources) {
                    int choices = getChoices().size();
                    if (source.choosesColor) {
                        getChoices().add(0, source.color);
                    }
                    Assert.assertTrue("could not activate recorded mana source " + source.name,
                            tap(source.name, source.ability, game));
                    Assert.assertEquals("mana source choice for " + source.name, choices, getChoices().size());
                    payment.mana.merge(ManaType.findByName(source.color), source.amount, Integer::sum);
                }
                getManaPool().lockManaType();
            }
            if (!spending.isEmpty()) {
                ManaType spent = ManaType.findByName(spending.remove(0));
                Assert.assertTrue("no " + spent + " in pool to pay " + unpaid.getText(),
                        getManaPool().get(spent) > 0);
                getManaPool().unlockManaType(spent);
                return true;
            }
            if (payment == null) {
                return super.playMana(ability, unpaid, promptText, game);
            }
            Mana remaining = unpaid.getMana();
            int objects = payment.script.objects.length - payment.nextObject;
            // Use the same outstanding colored symbols to choose a convoke color as Vellum did.
            if (objects > 0 && payment.script.method.equals("Convoke")) {
                payment.convoker = payment.script.objects[payment.nextObject];
                return payWithObjects(1, ability, unpaid, promptText, game);
            }
            if (objects > 0 && remaining.getGeneric() == objects && remaining.count() == objects) {
                if (payment.script.method.equals("Delve")) {
                    return payWithDelve(ability, unpaid, promptText, game);
                }
                // XMage unlocks one unit per prompt, even when improvise adds several.
                payment.improviseMana = objects - 1;
                return payWithObjects(objects, ability, unpaid, promptText, game);
            }
            if (payment.improviseMana > 0) {
                payment.improviseMana--;
                getManaPool().unlockManaType(ManaType.COLORLESS);
                return true;
            }
            ManaType color = payment.mana.entrySet().stream()
                    .filter(e -> e.getValue() > 0 && (e.getKey() == ManaType.COLORLESS
                            ? remaining.getColorless() : remaining.get(e.getKey())) > 0)
                    .map(Map.Entry::getKey).findFirst().orElse(null);
            if (color == null && remaining.getGeneric() > objects) {
                color = payment.mana.entrySet().stream().filter(e -> e.getValue() > 0)
                        .map(Map.Entry::getKey).findFirst().orElse(null);
            }
            Assert.assertNotNull("no recorded mana to pay " + unpaid.getText(), color);
            Assert.assertTrue("no " + color + " in pool to pay " + unpaid.getText(), getManaPool().get(color) > 0);
            payment.mana.merge(color, -1, Integer::sum);
            getManaPool().unlockManaType(color);
            return true;
        }

        private boolean payWithDelve(Ability ability, ManaCost unpaid, String promptText, Game game) {
            // With auto-payment off, XMage delves one card per special action.
            String name = payment.script.objects[payment.nextObject].name;
            long copies = getGraveyard().getCards(game).stream().filter(c -> isNamed(game, c.getId(), name)).count();
            payment.choosingObjects = 1;
            getChoices().add(0, "Exile a card");
            try {
                Assert.assertTrue(super.playMana(ability, unpaid, promptText, game));
                Assert.assertEquals("XMage did not exile " + name + " for delve", copies - 1,
                        getGraveyard().getCards(game).stream().filter(c -> isNamed(game, c.getId(), name)).count());
                payment.nextObject++;
                return true;
            } finally {
                payment.choosingObjects = 0;
            }
        }

        private boolean payWithObjects(int count, Ability ability, ManaCost unpaid, String promptText, Game game) {
            // XMage can select the only eligible permanent without calling chooseTarget.
            List<UUID> untapped = game.getBattlefield().getAllActivePermanents(getId()).stream()
                    .filter(p -> !p.isTapped()).map(Permanent::getId).collect(Collectors.toList());
            payment.choosingObjects = count;
            getChoices().add(0, payment.script.method);
            try {
                Assert.assertTrue(super.playMana(ability, unpaid, promptText, game));
                List<Permanent> tapped = untapped.stream().map(game::getPermanent)
                        .filter(p -> p != null && p.isTapped()).collect(Collectors.toList());
                for (int i = 0; i < count; i++) {
                    String name = payment.script.objects[payment.nextObject++].name;
                    Permanent selected = tapped.stream().filter(p -> paymentTarget(p, name)).findFirst()
                            .orElseThrow(() -> new AssertionError("XMage did not tap " + name + " for " + payment.script.method));
                    tapped.remove(selected);
                }
                Assert.assertTrue("XMage tapped extra permanents for " + payment.script.method, tapped.isEmpty());
                return true;
            } finally {
                payment.choosingObjects = 0;
                payment.convoker = null;
            }
        }

        /**
         * Activates the mana ability starting with `text` of the untapped permanent `name`.
         * XMage's own `activateManaAbility` would pick a Seachrome Coast for "{T}: Add {W}"
         * where Vellum tapped a Plains.
         */
        private boolean isWhole(String written, String wanted) {
            return written.equals(wanted) || written.equals(wanted + ".");
        }

        private boolean tap(String name, String text, Game game) {
            return tap(name, text, null, game);
        }

        private boolean tap(String name, String text, String reflectedColor, Game game) {
            // "{2}, {Q}: Add one mana of any color" untaps its source, so that one is tapped.
            boolean untaps = text.split(": ", 2)[0].contains("{Q}");
            // XMage's text has no reminder text ("({Q} is the untap symbol.)").
            text = text.replaceFirst(" \\([^()]*\\)$", "");
            // Command Tower's own "any color in your commander's color identity", which makes no
            // mana without a commander, starts as a granted "any color" does.
            // Vellum uses the printed mana ability before a basic land type's ability.
            // A painland's printed tap also deals damage, so its text extends the fixed tap.
            boolean fixedColored = text.matches("\\{T\\}: Add \\{[WUBRG]\\}");
            for (int rank = fixedColored ? 0 : 1; rank < 3; rank++) {
                for (Permanent permanent : game.getBattlefield().getAllActivePermanents(getId())) {
                    if (permanent.isTapped() != untaps || !named(permanent, name, namesSet)) {
                        continue;
                    }
                    for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                            .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                        // XMage leaves `{this}` in the text of a conditional mana ability.
                        // XMage writes an ability word in markup, "<i>Fathomless descent</i> &mdash;".
                        String written = ability.toString().replace("<i>", "").replace("</i>", "")
                                .replace("&mdash;", "\u2014");
                        written = written.replace("{this}", name);
                        String wanted = text.replace("{this}", name);
                        // `text` may leave out an ability word, which has no rules meaning (CR 207.2c).
                        String unnamed = written.replaceFirst("^[\\p{L}' ]+ \u2014 ", "");
                        boolean found = switch (rank) {
                            case 0 -> isWhole(unnamed.split("\\. ", 2)[0], wanted)
                                    && ability.getEffects().stream().anyMatch(DamageControllerEffect.class::isInstance);
                            case 1 -> isWhole(written, wanted) || isWhole(unnamed, wanted);
                            default -> written.startsWith(wanted) || unnamed.startsWith(wanted);
                        };
                        if (found) {
                            if (reflectedColor == null) {
                                return activateAbility(ability.copy(), game);
                            }
                            Set<ManaType> offered = ability.getProducableManaTypes(game);
                            Assert.assertTrue(name + " cannot reflect " + reflectedColor + "; XMage offers " + offered,
                                    offered.contains(ManaType.findByName(reflectedColor)));
                            int choices = getChoices().size();
                            if (offered.size() > 1) {
                                getChoices().add(0, reflectedColor);
                            }
                            boolean activated = activateAbility(ability.copy(), game);
                            Assert.assertTrue("could not tap " + name + " for " + reflectedColor, activated);
                            Assert.assertEquals("reflected mana choice for " + name, choices, getChoices().size());
                            return true;
                        }
                    }
                }
            }
            if (tapOfferedColor(name, text, game)) {
                return true;
            }
            String found = game.getBattlefield().getAllActivePermanents(getId()).stream()
                    .filter(p -> named(p, name, namesSet))
                    .map(p -> (p.isTapped() ? "tapped " : "untapped ")
                            + p.getAbilities(game).getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game))
                    .collect(java.util.stream.Collectors.joining(", "));
            throw new AssertionError("no untapped " + name + " of " + getName() + " has " + text
                    + "; XMage has: " + found);
        }

        /**
         * Activates the one ability XMage writes for a choice of colors, as "{1}: Add {R}, {W},
         * or {B}", where `text` names the single color chosen, as "{1}: Add {W}".
         */
        private boolean tapOfferedColor(String name, String text, Game game) {
            Matcher wanted = Pattern.compile("(.*: Add )\\{([WUBRG])\\}").matcher(text);
            if (!wanted.matches()) {
                return false;
            }
            String color = new String[] {"White", "Blue", "Black", "Red", "Green"}[
                    "WUBRG".indexOf(wanted.group(2))];
            for (Permanent permanent : game.getBattlefield().getAllActivePermanents(getId())) {
                if (permanent.isTapped() || !named(permanent, name, namesSet)) {
                    continue;
                }
                for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                        .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                    String written = ability.toString();
                    if (!written.startsWith(wanted.group(1))) {
                        continue;
                    }
                    String offered = written.substring(wanted.group(1).length()).split("\\.")[0];
                    if (offered.contains(" or ") && offered.contains("{" + wanted.group(2) + "}")) {
                        getChoices().add(0, color);
                        return activateAbility(ability.copy(), game);
                    }
                }
            }
            return false;
        }

        /** Replays mana when a land type change and a grant may both affect the source. */
        private boolean tapChangedMana(String name, String symbol, String color, String priced, Game game) {
            for (Permanent permanent : game.getBattlefield().getAllActivePermanents(getId())) {
                if (permanent.isTapped() || !named(permanent, name, namesSet)) {
                    continue;
                }
                for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                        .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                    if (ability.toString().startsWith("{T}: Add one mana of any color")) {
                        getChoices().add(0, color);
                        return activateAbility(ability.copy(), game);
                    }
                }
                for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                        .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                    if (ability.toString().startsWith("{T}: Add " + symbol)) {
                        return activateAbility(ability.copy(), game);
                    }
                }
                for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                        .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                    if (!priced.isEmpty() && ability.toString().startsWith(priced)) {
                        if (priced.endsWith("any color")) {
                            getChoices().add(0, color);
                        }
                        return activateAbility(ability.copy(), game);
                    }
                }
                // "{T}, Pay 1 life: Add one mana of any color." given to a land that lost its type.
                for (ActivatedManaAbilityImpl ability : permanent.getAbilities(game)
                        .getAvailableActivatedManaAbilities(Zone.BATTLEFIELD, getId(), game)) {
                    if (ability.toString().matches(
                            "(?s)\\{T\\}, Pay \\d+ life: Add one mana of any color.*")) {
                        getChoices().add(0, color);
                        return activateAbility(ability.copy(), game);
                    }
                }
            }
            throw new AssertionError("no untapped " + name + " of " + getName() + " makes " + color);
        }

        /** The permanent the starting position gave this alias. */
        private Permanent setupPermanent(String alias, Game game) {
            UUID id = getAliasByName(alias);
            Permanent permanent = game.getPermanent(id);
            // The setup alias for a double-faced card names its whole card.
            if (permanent == null && id != null) {
                Card card = game.getCard(id);
                if (card instanceof DoubleFacedCard dfc) {
                    permanent = game.getPermanent(dfc.getLeftHalfCard().getId());
                    if (permanent == null) {
                        permanent = game.getPermanent(dfc.getRightHalfCard().getId());
                    }
                }
            }
            Assert.assertNotNull("no setup permanent with alias " + alias, permanent);
            return permanent;
        }

        @Override
        public void untap(Game game) {
            if (!skipOpeningUntap || game.getTurnNum() != 1) {
                super.untap(game);
            }
        }

        @Override
        public void beginTurn(Game game) {
            for (TransformingDoubleFacedCard card : startingTransformed) {
                Card back = card.getRightHalfCard();
                Permanent permanent = game.getPermanent(back.getId());
                Assert.assertTrue("no setup permanent named " + back.getName(), permanent instanceof PermanentCard);
                // XMage's PermanentCard constructor links the faces only when both are permanents.
                // Restore the original card before play. CR 202.3b calculates mana value
                // "as though it had the mana cost of its front face."
                try {
                    java.lang.reflect.Field original = PermanentCard.class.getDeclaredField("card");
                    original.setAccessible(true);
                    original.set(permanent, card.getLeftHalfCard().copy());
                } catch (ReflectiveOperationException e) {
                    throw new IllegalStateException("XMage's permanent has no original card field", e);
                }
                permanent.setSecondCardFace(back);
                permanent.setTransformed(true);
            }
            startingTransformed.clear();
            // XMage cheats setup cards onto the battlefield before the first beginTurn.
            // Vellum starts with those permanents already there, so their entry chapters never trigger.
            for (Map.Entry<String, Integer> setup : startingLore.entrySet()) {
                String alias = setup.getKey();
                Permanent permanent = setupPermanent(alias, game);
                for (TriggeredAbility ability : game.getState().getTriggered(getId())) {
                    if (permanent.getId().equals(ability.getSourceId()) && SagaAbility.isChapterAbility(ability)) {
                        game.getState().removeTriggeredAbility(ability);
                    }
                }
                Counters counters = permanent.getCounters(game);
                counters.remove(CounterType.LORE.getName());
                int count = setup.getValue();
                if (count > 0) {
                    counters.addCounter(CounterType.LORE.createInstance(count));
                }
            }
            startingLore.clear();
            for (Map.Entry<UUID, String> setup : startingModes) {
                for (Permanent permanent : game.getBattlefield().getAllActivePermanents(setup.getKey())) {
                    if (permanent.getName().equals(setup.getValue())) {
                        game.getState().setValue(permanent.getId() + "_modeChoice", null);
                    }
                }
            }
            startingModes.clear();
            for (String alias : clearStartingPlusOneCounters) {
                Permanent permanent = setupPermanent(alias, game);
                permanent.getCounters(game).remove(CounterType.P1P1.getName());
            }
            clearStartingPlusOneCounters.clear();
            // Both players' permanents are in play before the first turn. Replace the
            // counters XMage gave them as they entered, without firing a counter event.
            if (game.getTurnNum() == 1) {
                for (Player player : game.getPlayers().values()) {
                    if (player instanceof VellumTestPlayer owner) {
                        owner.replaceStartingCounters(game);
                        owner.linkStartingExile(game);
                    }
                }
            }
            super.beginTurn(game);
        }

        private void replaceStartingCounters(Game game) {
            for (Map.Entry<String, Map.Entry<CounterType, Integer>> setup : startingCounters.entrySet()) {
                Permanent permanent = setupPermanent(setup.getKey(), game);
                Counters counters = permanent.getCounters(game);
                counters.clear();
                int count = setup.getValue().getValue();
                if (count > 0) {
                    counters.addCounter(setup.getValue().getKey().createInstance(count));
                }
            }
            startingCounters.clear();
        }

        /**
         * A card whose permission reads a watcher of its own, as Ian Malcolm, Chaotician's does,
         * and not the exile zone, records each card it exiles with the watcher's static
         * {@code addCard}.
         */
        private static void recordInWatchers(Permanent permanent, Card card, Game game) {
            for (Ability ability : permanent.getAbilities(game)) {
                for (mage.watchers.Watcher watcher : ability.getWatchers()) {
                    try {
                        java.lang.reflect.Method add = watcher.getClass().getDeclaredMethod(
                                "addCard", mage.MageObjectReference.class, Card.class, Game.class);
                        if (java.lang.reflect.Modifier.isStatic(add.getModifiers())) {
                            add.setAccessible(true);
                            add.invoke(null, new mage.MageObjectReference(permanent, game), card, game);
                        }
                    } catch (NoSuchMethodException e) {
                        // This watcher keeps no exiled cards.
                    } catch (ReflectiveOperationException e) {
                        throw new IllegalStateException("cannot record a linked exile", e);
                    }
                }
            }
        }

        private void linkStartingExile(Game game) {
            for (Map.Entry<String, String[]> setup : startingLinkedExile.entrySet()) {
                Permanent permanent = setupPermanent(setup.getKey(), game);
                int[] opts = startingLinkedExileOptions.get(setup.getKey());
                int offset = opts != null ? opts[0] : 0;
                boolean mainCard = opts != null && opts[1] != 0;
                boolean saveState = opts != null && opts[2] != 0;
                var exile = game.getExile();
                var keyId = mainCard ? permanent.getMainCard().getId() : permanent.getId();
                var zcc = (mainCard
                        ? permanent.getMainCard().getZoneChangeCounter(game)
                        : permanent.getZoneChangeCounter(game)) + offset;
                var zoneId = CardUtil.getExileZoneId(game, keyId, zcc);
                var zone = exile.createZone(zoneId, permanent.getIdName());
                if (saveState) {
                    game.getState().setValue(permanent.getId().toString(), zoneId);
                }
                for (String alias : setup.getValue()) {
                    UUID cardId = getAliasByName(alias);
                    exile.moveToAnotherZone(game.getCard(cardId), game, zone);
                    permanent.imprint(cardId, game);
                    recordInWatchers(permanent, game.getCard(cardId), game);
                }
            }
            startingLinkedExile.clear();
            startingLinkedExileOptions.clear();
        }

        @Override
        public void selectAttackers(Game game, UUID attackingPlayerId) {
            acceptDeclaredAttacks(game);
            super.selectAttackers(game, attackingPlayerId);
            declaredAttackers.addAll(game.getCombat().getAttackers());
        }

        /**
         * XMage declares required attackers before asking the test player for optional
         * attacks. If there are none to choose, priority is the first callback. Consume a
         * command once its creature and defender match a declaration already made.
         */
        private void acceptDeclaredAttacks(Game game) {
            for (UUID id : game.getCombat().getAttackers()) {
                Permanent attacker = game.getPermanent(id);
                if (attacker == null || !getId().equals(attacker.getControllerId())
                        || !declaredAttackers.add(id)) {
                    continue;
                }
                UUID defenderId = game.getCombat().getDefenderId(id);
                if (defenderId == null) {
                    continue;
                }
                Player defender = game.getPlayer(defenderId);
                Permanent permanent = game.getPermanent(defenderId);
                getActions().stream()
                        .filter(action -> action.getTurnNum() == game.getTurnNum()
                                && action.getStep() == PhaseStep.DECLARE_ATTACKERS)
                        .filter(action -> matchesDeclaredAttack(action.getAction(), attacker, defender, permanent))
                        .findFirst().ifPresent(getActions()::remove);
            }
        }

        private boolean matchesDeclaredAttack(String command, Permanent attacker, Player defender, Permanent permanent) {
            if (!command.startsWith("attack:")) {
                return false;
            }
            String[] parts = command.substring("attack:".length()).split("\\$", 2);
            if (parts.length != 2 || !hasObjectTargetNameOrAlias(attacker, parts[0])) {
                return false;
            }
            return (defender != null && parts[1].equals("defendingPlayer=" + defender.getName()))
                    || (permanent != null && parts[1].startsWith("permanent=")
                            && hasObjectTargetNameOrAlias(permanent, parts[1].substring("permanent=".length())));
        }

        @Override
        public void selectBlockers(Ability source, Game game, UUID defendingPlayerId) {
            acceptDeclaredBlocks(game);
            super.selectBlockers(source, game, defendingPlayerId);
        }

        /**
         * XMage declares a block that a requirement on one attacker forces, such as Lure's "all
         * creatures able to block enchanted creature do so", before it asks the test player
         * (`Combat.retrieveMustBlockAttackerRequirements`). The same block scripted again fails as
         * "already blocking the maximum amount of creatures". Consume a command once its blocker
         * and attacker match a block already declared. XMage puts a creature that two such
         * requirements apply to on the first attacker it finds, while CR 509.1c lets the player
         * obey either one, so a command that sends the creature to another attacker takes it out of
         * the block XMage made. XMage then checks the scripted declaration against the requirements.
         */
        private void acceptDeclaredBlocks(Game game) {
            List<UUID> moved = new ArrayList<>();
            for (CombatGroup group : game.getCombat().getGroups()) {
                for (UUID blockerId : group.getBlockers()) {
                    Permanent blocker = game.getPermanent(blockerId);
                    if (blocker == null || !getId().equals(blocker.getControllerId())) {
                        continue;
                    }
                    for (UUID attackerId : group.getAttackers()) {
                        Permanent attacker = game.getPermanent(attackerId);
                        if (attacker == null) {
                            continue;
                        }
                        getActions().stream()
                                .filter(action -> action.getTurnNum() == game.getTurnNum())
                                .filter(action -> matchesDeclaredBlock(action.getAction(), blocker, attacker))
                                .findFirst().ifPresent(getActions()::remove);
                    }
                }
            }
            for (CombatGroup group : game.getCombat().getGroups()) {
                for (UUID blockerId : group.getBlockers()) {
                    Permanent blocker = game.getPermanent(blockerId);
                    if (blocker != null && getId().equals(blocker.getControllerId())
                            && blocker.getMaxBlocks() > 0 && blocker.getBlocking() >= blocker.getMaxBlocks()
                            && getActions().stream().anyMatch(action -> action.getTurnNum() == game.getTurnNum()
                                    && namesBlocker(action.getAction(), blocker))) {
                        moved.add(blockerId);
                    }
                }
            }
            for (UUID blockerId : moved) {
                game.getCombat().removeBlocker(blockerId, game);
            }
        }

        private boolean namesBlocker(String command, Permanent blocker) {
            if (!command.startsWith("block:")) {
                return false;
            }
            String[] parts = command.substring("block:".length()).split("\\$", 2);
            return parts.length == 2 && hasObjectTargetNameOrAlias(blocker, parts[0]);
        }

        private boolean matchesDeclaredBlock(String command, Permanent blocker, Permanent attacker) {
            if (!command.startsWith("block:")) {
                return false;
            }
            String[] parts = command.substring("block:".length()).split("\\$", 2);
            return parts.length == 2
                    && hasObjectTargetNameOrAlias(blocker, parts[0])
                    && hasObjectTargetNameOrAlias(attacker, parts[1]);
        }

        /** Whether the top object of the stack is from a source named `name`. */
        private boolean topIsFrom(String name, Game game) {
            StackObject top = game.getStack().getFirstOrNull();
            if (top == null) {
                return false;
            }
            MageObject source = game.getObject(top.getSourceId());
            return source == null || source.getName().startsWith(name) || name.startsWith(source.getName());
        }

        /**
         * Puts cards on top without asking their order when they share one name, as
         * Doomsday's five Islands: any order is the same, and Vellum does not ask.
         */
        @Override
        public boolean putCardsOnTopOfLibrary(Cards cards, Game game, Ability source, boolean anyOrder) {
            boolean differ = cards.getCards(game).stream().map(Card::getName).distinct().count() > 1;
            return super.putCardsOnTopOfLibrary(cards, game, source, anyOrder && differ);
        }

        /**
         * Removes `action` and the waits before it, which are over. A wait left behind would
         * pass as soon as the command puts something on the stack, as sacrificing Chromatic
         * Star for mana does.
         */
        private void finish(PlayerAction action) {
            List<PlayerAction> actions = getActions();
            List<PlayerAction> waits = actions.subList(0, actions.indexOf(action)).stream()
                    .filter(a -> a.getAction().startsWith("waitStackResolved")
                            && a.getTurnNum() == action.getTurnNum() && a.getStep() == action.getStep())
                    .collect(Collectors.toList());
            actions.removeAll(waits);
            actions.remove(action);
        }

        @Override
        public boolean priority(Game game) {
            if (game.getTurnStepType() == PhaseStep.DECLARE_ATTACKERS) {
                acceptDeclaredAttacks(game);
            } else {
                declaredAttackers.clear();
            }
            // The optional choices of questions that never came.
            getChoices().removeIf(choice -> overdue(choice, game));
            // The first command for this turn and step, past the waits that are already over.
            for (PlayerAction action : getActions()) {
                if (action.getTurnNum() != game.getTurnNum() || action.getStep() != game.getTurnStepType()) {
                    continue;
                }
                if (action.getAction().startsWith("waitStackResolved") && game.getStack().isEmpty()) {
                    continue;
                }
                if (action.getAction().equals(PASS)) {
                    getActions().remove(action);
                    pass(game);
                    return false;
                }
                if (action.getAction().startsWith(STACK)) {
                    String[] counts = action.getAction().substring(STACK.length()).split("\t");
                    long spells = game.getStack().stream().filter(Spell.class::isInstance).count();
                    if (spells != Integer.parseInt(counts[0])
                            || game.getStack().size() - spells != Integer.parseInt(counts[1])
                            || counts.length > 2 && !topIsFrom(counts[2], game)) {
                        pass(game);
                        return false;
                    }
                    getActions().remove(action);
                    return priority(game);
                }
                if (action.getAction().startsWith(RESOLVE)) {
                    StackObject top = game.getStack().getFirstOrNull();
                    if (top != null && (action.getAction().equals(RESOLVE)
                            || hasObjectTargetNameOrAlias(top, action.getAction().substring(RESOLVE.length() + 1)))) {
                        getActions().remove(action);
                    }
                    pass(game);
                    return false;
                }
                if (action.getAction().startsWith(TAP_REFLECTED_MANA)) {
                    finish(action);
                    String[] parts = action.getAction().substring(TAP_REFLECTED_MANA.length()).split("\t", 3);
                    return tap(parts[0], parts[1], parts[2], game);
                }
                if (action.getAction().startsWith(TAP_CHANGED_MANA)) {
                    finish(action);
                    String[] parts = action.getAction().substring(TAP_CHANGED_MANA.length()).split("\t", -1);
                    tapChangedMana(parts[0], parts[1], parts[2], parts[3], game);
                    return true;
                }
                if (action.getAction().startsWith(TAP)) {
                    finish(action);
                    String[] parts = action.getAction().substring(TAP.length()).split("\t", 3);
                    if (parts.length == 2) {
                        tap(parts[0], parts[1], game);
                        return true;
                    }
                    boolean automatic = getManaPool().isAutoPayment();
                    spending.addAll(Arrays.asList(parts[2].split(",")));
                    getManaPool().setAutoPayment(false);
                    try {
                        tap(parts[0], parts[1], game);
                        Assert.assertTrue("XMage did not spend " + spending, spending.isEmpty());
                    } finally {
                        spending.clear();
                        getManaPool().setAutoPayment(automatic);
                    }
                    return true;
                }
                if (action instanceof PoolCommand) {
                    return payFromPool((PoolCommand) action, game);
                }
                if (action instanceof RandomActivation) {
                    activateWithRandomTarget((RandomActivation) action, game);
                    finish(action);
                    return true;
                }
                if (action instanceof CastCommand) {
                    CastCommand cast = (CastCommand) action;
                    castCost = cast.cost;
                    castExileCount = cast.exileCount;
                    boolean automatic = getManaPool().isAutoPayment();
                    if (cast.payment != null) {
                        payment = new PaymentReplay(cast.payment);
                        getManaPool().setAutoPayment(false);
                    }
                    try {
                        boolean result = tryUnlistedZeroTargetCast(cast, game)
                                || tryUnlistedPaidCast(cast, game) || super.priority(game);
                        if (!getActions().contains(cast)) {
                            assertCastCost(game);
                            Assert.assertTrue("XMage did not finish the recorded payment",
                                    payment == null || payment.finished());
                        }
                        return result;
                    } finally {
                        castCost = null;
                        freeCast = null;
                        castExileCount = null;
                        if (payment != null) {
                            getManaPool().setAutoPayment(automatic);
                            payment = null;
                        }
                    }
                }
                if (tryUnlistedZeroTargetCast(action, game) || tryUnlistedActivation(action, game)) {
                    return true;
                }
                break;
            }
            return super.priority(game);
        }

        private void activateWithRandomTarget(RandomActivation action, Game game) {
            String selector = action.getAction();
            ActivatedAbility chosen = getPlayable(game, true).stream()
                    .filter(ability -> hasAbilityTargetNameOrAlias(game, ability, selector))
                    .findFirst().orElseThrow(() -> new AssertionError("could not find " + selector)).copy();
            var adjuster = chosen.getTargetAdjuster();
            // XMage draws inside TargetImpl, bypassing TestPlayer's choice queue. Supply the
            // result while the ability announces targets so its normal target events still fire.
            chosen.setTargetAdjuster((ability, liveGame) -> {
                if (adjuster != null) {
                    adjuster.adjustTargets(ability, liveGame);
                }
                Assert.assertEquals("number of target specifications for " + selector, 1, ability.getTargets().size());
                Target target = ability.getTargets().get(0);
                Assert.assertTrue(selector + " must draw one random target",
                        target.isRandom() && target.getMaxNumberOfTargets() == 1);
                UUID id = target.possibleTargets(getId(), ability, liveGame).stream()
                        .filter(candidate -> {
                            if (action.target.startsWith("targetPlayer=")) {
                                Player player = liveGame.getPlayer(candidate);
                                return player != null && player.getName().equals(action.target.substring(13));
                            }
                            return hasObjectTargetNameOrAlias(liveGame.getObject(candidate), action.target);
                        })
                        .findFirst().orElseThrow(() -> new AssertionError("illegal random target " + action.target));
                target.addTarget(id, ability, liveGame);
                Assert.assertTrue("random target was not selected for " + selector, target.isChoiceSelected());
            });
            Assert.assertTrue("could not activate " + selector, activateAbility(chosen, game));
        }

        /** Activates an ability with {X} that XMage's list of playable abilities leaves out. */
        private boolean tryUnlistedActivation(PlayerAction action, Game game) {
            String command = action.getAction();
            if (!command.startsWith(ACTIVATE_ABILITY) || command.contains("$")
                    || !command.contains("{X}")) {
                return false;
            }
            String selector = command.substring(ACTIVATE_ABILITY.length());
            if (getPlayable(game, true).stream().anyMatch(
                    ability -> hasAbilityTargetNameOrAlias(game, ability, selector))) {
                return false;
            }
            // The AI can omit a waterbend with no mana available. CR 701.67a also
            // allows untapped artifacts and creatures. The activation still checks and pays its cost.
            // XMage also omits, and refuses to activate, "X target creatures" where no creature is a
            // legal target: before X is chosen it asks for one target. With X as 0 the ability has
            // no target (CR 107.3a, CR 601.2c). XMage sets the real number once X is announced.
            List<ActivatedAbility> matches = game.getBattlefield().getAllActivePermanents(getId()).stream()
                    .flatMap(permanent -> permanent.getAbilities(game).stream())
                    .filter(ActivatedAbility.class::isInstance).map(ActivatedAbility.class::cast)
                    .filter(ability -> (ability.getTargets().isEmpty()
                            && ability.getManaCostsToPay().stream().anyMatch(WaterbendXCost.class::isInstance)
                            || omittedForTargets(ability, game))
                            && hasAbilityTargetNameOrAlias(game, ability, selector))
                    .collect(Collectors.toList());
            if (matches.size() != 1) {
                return false;
            }
            ActivatedAbility chosen = matches.get(0).copy();
            if (omittedForTargets(chosen, game)) {
                chosen.getTargets().clear();
            }
            Assert.assertTrue("could not activate " + selector + " with the recorded X",
                    activateAbility(chosen, game));
            finish(action);
            return true;
        }

        /** Whether `ability` has X targets, no legal one, and other costs that can be paid. */
        private boolean omittedForTargets(ActivatedAbility ability, Game game) {
            if (!(ability.getTargetAdjuster() instanceof TargetsCountAdjuster)
                    || ability.getTargets().canChoose(getId(), ability, game)
                    || !ability.getCosts().canPay(ability, ability, getId(), game)) {
                return false;
            }
            if (ability.getTargetAdjuster() instanceof XTargetsCountAdjuster) {
                return true;
            }
            // Some spells use the generic adjuster with GetXValue. Check that it
            // actually leaves no targets at the recorded X of 0.
            if (!(ability instanceof SpellAbility) || !queued("X=0"::equals)
                    || ability.getManaCostsToPay().getVariableCosts().isEmpty()) {
                return false;
            }
            ActivatedAbility probe = ability.copy();
            probe.adjustTargets(game);
            return probe.getTargets().isEmpty();
        }

        /** Casts a spell whose legal X of 0 XMage omits because it checks its targets before X. */
        private boolean tryUnlistedZeroTargetCast(PlayerAction action, Game game) {
            String command = action.getAction();
            if (!command.startsWith(ACTIVATE_CAST) || command.contains("$")
                    || castCost != null && !NORMAL_COST.equals(castCost)) {
                return false;
            }
            String name = command.substring(ACTIVATE_CAST.length());
            for (Card card : getHand().getCards(game)) {
                if (!hasObjectTargetNameOrAlias(card, name)) {
                    continue;
                }
                SpellAbility ability = card.getSpellAbility();
                if (ability == null || !omittedForTargets(ability, game)
                        || getPlayable(game, true).stream().anyMatch(a -> card.getId().equals(a.getSourceId()))) {
                    return false;
                }
                SpellAbility chosen = ability.copy();
                chosen.getTargets().clear();
                Assert.assertTrue("could not cast " + name + " with X of 0", activateAbility(chosen, game));
                finish(action);
                return true;
            }
            return false;
        }

        boolean canCastFrom(Zone zone, String name, Game game) {
            return getPlayable(game, true).stream()
                    .filter(SpellAbility.class::isInstance)
                    .anyMatch(ability -> {
                        UUID source = ability.getSourceId();
                        Card card = game.getCard(source);
                        return card != null && game.getState().getZone(source) == zone
                                && card.getName().equals(name)
                                && !refusedOnceProposed((SpellAbility) ability, card, zone, game);
                    });
        }

        /**
         * Whether an effect refuses the spell that `ability` would put on the stack. XMage asks
         * those that read the proposed spell, such as its mana value, only once it is there
         * (CR 601.2e), so its list of playable spells still has it. A spell with {X} is refused
         * if it is with X as 0 and as 1, which show both an odd and an even mana value.
         */
        private boolean refusedOnceProposed(SpellAbility ability, Card card, Zone zone, Game game) {
            int most = card.getManaCost().containsX() ? 1 : 0;
            for (int x = 0; x <= most; x++) {
                Game probe = game.createSimulationForPlayableCalc();
                SpellAbility proposed = ability.copy();
                proposed.setCostsTag("X", x);
                Spell spell = new Spell(card, proposed, getId(), zone, probe);
                if (proposed.getSpellAbilityCastMode().isFaceDown()) {
                    spell.setFaceDown(true, probe);
                }
                probe.getStack().push(probe, spell);
                GameEvent event = GameEvent.getEvent(GameEvent.EventType.CAST_SPELL_LATE,
                        proposed.getId(), proposed, getId());
                event.setZone(zone);
                if (!probe.getContinuousEffects().preventedByRuleModification(event, proposed, probe, true)) {
                    return false;
                }
            }
            return true;
        }

        boolean canActivateOn(String name, Game game) {
            return computer.getPlayable(game, true, Zone.ALL, false).stream()
                    .filter(ability -> ability.getAbilityType() == AbilityType.ACTIVATED_NONMANA)
                    .anyMatch(ability -> {
                        Permanent permanent = game.getPermanent(ability.getSourceId());
                        if (permanent != null) {
                            return permanent.isControlledBy(getId()) && named(permanent, name, namesSet);
                        }
                        Card card = getHand().get(ability.getSourceId(), game);
                        if (card == null) {
                            card = getGraveyard().get(ability.getSourceId(), game);
                        }
                        if (card == null) {
                            card = game.getExile().getCard(ability.getSourceId(), game);
                        }
                        return card != null && card.getName().equals(name);
                    });
        }

        /**
         * Runs a cast or activation whose generic mana XMage would otherwise pay with other
         * colors of the pool than Vellum did.
         */
        private boolean payFromPool(PoolCommand command, Game game) {
            boolean automatic = getManaPool().isAutoPayment();
            spending.addAll(command.spent);
            getManaPool().setAutoPayment(false);
            // Some sources have to be activated during the cast. Keep that script
            // when the payment also specifies which colors pay the generic cost.
            if (command.paid instanceof CastCommand cast) {
                castCost = cast.cost;
                castExileCount = cast.exileCount;
                payment = cast.payment == null ? null : new PaymentReplay(cast.payment);
            }
            try {
                boolean result;
                if (command.paid instanceof RandomActivation) {
                    activateWithRandomTarget((RandomActivation) command.paid, game);
                    finish(command);
                    result = true;
                } else {
                    result = super.priority(game);
                }
                if (!getActions().contains(command)) {
                    assertCastCost(game);
                    Assert.assertTrue("XMage did not spend " + spending, spending.isEmpty());
                }
                return result;
            } finally {
                castCost = null;
                freeCast = null;
                castExileCount = null;
                payment = null;
                spending.clear();
                getManaPool().setAutoPayment(automatic);
            }
        }

        private void assertCastCost(Game game) {
            Assert.assertTrue("XMage did not offer " + castCost,
                    castCost == null || NORMAL_COST.equals(castCost)
                            || (FREE_COST.equals(castCost) && freeCast != null
                                    && game.getStack().getSpell(freeCast) != null));
        }

        private boolean tryUnlistedPaidCast(CastCommand cast, Game game) {
            String command = cast.getAction();
            if (payment == null || !List.of("Improvise", "Mana").contains(payment.script.method)
                    || !game.getStack().isEmpty() || !command.startsWith(ACTIVATE_CAST) || command.contains("$")) {
                return false;
            }
            // The AI can omit a spell that needs a sacrifice for mana or more improvise
            // than the printed generic cost. Let the actual cast check and pay the cost.
            String name = command.substring(ACTIVATE_CAST.length());
            for (Card card : getHand().getCards(game)) {
                if (!hasObjectTargetNameOrAlias(card, name)) {
                    continue;
                }
                SpellAbility ability = card.getSpellAbility();
                if (ability == null || !ability.getTargets().isEmpty()
                        || getPlayable(game, true).stream().anyMatch(a -> a.getId().equals(ability.getId()))) {
                    return false;
                }
                List<PlayerAction> actions = getActions();
                actions.subList(0, actions.indexOf(cast)).removeIf(wait ->
                        wait.getTurnNum() == cast.getTurnNum() && wait.getStep() == cast.getStep()
                                && wait.getAction().startsWith("waitStackResolved"));
                Assert.assertTrue("could not cast " + name + " with the recorded " + payment.script.method + " payment",
                        activateAbility(ability.copy(), game));
                actions.remove(cast);
                return true;
            }
            return false;
        }
    }

    /**
     * Two players play XMage's usual duel. A `@Seats` method plays a free-for-all of that many
     * players in which each may attack any other (CR 802.2). XMage plays players it creates in the
     * order A, then the last one created, and back to B ("Player order: A -> D -> C -> B" in its
     * own multiplayer test bases), or XMage's `CommanderFreeForAll`,
     * where each starts at 40 life (CR 903.7) with a command zone.
     */
    @Override
    protected Game createNewGameAndPlayers() throws mage.game.GameException, java.io.FileNotFoundException {
        Seats seats;
        try {
            seats = getClass().getMethod(testName.getMethodName()).getAnnotation(Seats.class);
        } catch (NoSuchMethodException e) {
            throw new IllegalStateException(e);
        }
        if (seats == null) {
            return super.createNewGameAndPlayers();
        }
        Game game = seats.commander()
                ? new mage.game.CommanderFreeForAll(mage.constants.MultiplayerAttackOption.MULTIPLE,
                        RangeOfInfluence.ALL, mage.game.mulligan.MulliganType.GAME_DEFAULT.getMulligan(0), 40, 7)
                : new mage.game.FreeForAll(mage.constants.MultiplayerAttackOption.MULTIPLE,
                        RangeOfInfluence.ALL, mage.game.mulligan.MulliganType.GAME_DEFAULT.getMulligan(0), 20, 7);
        TestPlayer[] seated = new TestPlayer[seats.value()];
        String[] names = {"PlayerA", "PlayerB", "PlayerC", "PlayerD", "PlayerE", "PlayerF"};
        for (int i = 0; i < seated.length; i++) {
            seated[i] = createPlayer(game, names[i]);
        }
        playerA = seated[0];
        playerB = seated[1];
        playerC = seated.length > 2 ? seated[2] : null;
        playerD = seated.length > 3 ? seated[3] : null;
        playerE = seated.length > 4 ? seated[4] : null;
        playerF = seated.length > 5 ? seated[5] : null;
        return game;
    }

    @Override
    protected TestPlayer createNewPlayer(String playerName, RangeOfInfluence rangeOfInfluence) {
        return new VellumTestPlayer(new TestComputerPlayer(playerName, rangeOfInfluence), namesSet);
    }

    /**
     * Makes every seated player strict, or none. XMage's base method reads its own fields, which
     * the fields above hide for the third and fourth players, and it has none for the fifth and
     * sixth.
     */
    @Override
    protected void setStrictChooseMode(boolean enable) {
        for (TestPlayer player : new TestPlayer[] {playerA, playerB, playerC, playerD, playerE, playerF}) {
            if (player != null) {
                player.setChooseStrictMode(enable);
            }
        }
    }

    /** Lets XMage finish resolving the stack after the last scripted action. */
    protected void leaveStackUnscripted(int turn, PhaseStep step, TestPlayer player) {
        runCode(LEAVE_STACK, turn, step, player, (info, who, game) -> setStrictChooseMode(false));
    }

    @Override
    public void assertActionsMustBeEmpty(TestPlayer player) {
        if (currentGame.hasEnded()) {
            // Paying the last life can end the game before priority returns for this callback.
            player.getActions().removeIf(action -> LEAVE_STACK.equals(action.getActionName()));
        }
        super.assertActionsMustBeEmpty(player);
    }

    /** `player` passes priority at its first priority in this turn and step. */
    protected void passPriority(int turn, PhaseStep step, TestPlayer player) {
        player.addAction(new PlayerAction("pass priority", turn, step, PASS));
    }

    protected void activateWithRandomTarget(int turn, PhaseStep step, TestPlayer player, String selector, String target) {
        player.addAction(new RandomActivation(turn, step, selector, target));
    }

    /**
     * `player` passes priority until the stack has something on it, then once more, to let the
     * top object resolve. XMage's `waitStackResolved` for one object is done at once on an empty
     * stack, before the other player has cast what it was to wait for.
     */
    protected void resolveTop(int turn, PhaseStep step, TestPlayer player) {
        player.addAction(new PlayerAction("resolve the top object", turn, step, RESOLVE));
    }

    /**
     * `player` passes priority until the stack holds exactly `spells` spells and `abilities`
     * other objects, then goes on to its next command. XMage runs a command as soon as its
     * player holds priority, so a command that Vellum made at that stack would otherwise run
     * earlier. A count of objects alone is not enough: with Uro cast, its spell alone on the
     * stack has the size of one of its enter triggers alone, and Stifle, cast at the next
     * priority with both triggers on the stack, could counter the draw trigger.
     */
    protected void waitStack(int turn, PhaseStep step, TestPlayer player, int spells, int abilities) {
        player.addAction(new PlayerAction("wait for " + spells + " spells and " + abilities + " abilities on the stack",
                turn, step, STACK + spells + "\t" + abilities));
    }

    /** As {@link #waitStack}, and until the top object is from a source named `top`. */
    protected void waitStackTop(int turn, PhaseStep step, TestPlayer player, int spells, int abilities, String top) {
        player.addAction(new PlayerAction("wait for " + top + " on top of the stack",
                turn, step, STACK + spells + "\t" + abilities + "\t" + top));
    }

    /** Passes until the named spell is on top, then passes to let it resolve. */
    protected void resolveSpell(int turn, PhaseStep step, TestPlayer player, String spell) {
        player.addAction(new PlayerAction("resolve " + spell, turn, step, RESOLVE + "\t" + spell));
    }

    /**
     * `player` activates the mana ability whose text starts with `text` of an untapped
     * permanent named `card` that it controls, at its first priority in this turn and step.
     */
    protected void tapSource(int turn, PhaseStep step, TestPlayer player, String card, String text) {
        player.addAction(new PlayerAction("tap " + card, turn, step, TAP + card + "\t" + text));
    }

    /**
     * {@link #tapSource} for an ability with a mana cost, paid with mana of the colors `spent`
     * names, as "Black,Blue". Left to itself XMage pays from the pool in an order of its own
     * (colorless, then black, blue and on), which can spend a color the spell still needs.
     */
    protected void tapSource(int turn, PhaseStep step, TestPlayer player, String card, String text, String spent) {
        player.addAction(new PlayerAction("tap " + card, turn, step,
                TAP + card + "\t" + text + "\t" + spent));
    }

    /** A land reflecting another land's mana asks its type only when it can produce several. */
    protected void tapReflectedMana(int turn, PhaseStep step, TestPlayer player, String card, String text, String color) {
        player.addAction(new PlayerAction("tap " + card, turn, step,
                TAP_REFLECTED_MANA + card + "\t" + text + "\t" + color));
    }

    /** Taps a source for its recorded color, selecting an ability present in this game. */
    protected void tapChangedMana(int turn, PhaseStep step, TestPlayer player, String card, String symbol, String color, String priced) {
        player.addAction(new PlayerAction("tap " + card, turn, step,
                TAP_CHANGED_MANA + card + "\t" + symbol + "\t" + color + "\t" + priced));
    }

    @Override
    public void block(int turn, TestPlayer player, String blocker, String attacker) {
        if (!EmptyNames.replaceTestCommandByObjectName(attacker).isEmpty()) {
            super.block(turn, player, blocker, attacker);
            return;
        }
        // The test player's split drops a trailing empty field. A face-down attacker has
        // an empty name, so keep that field before one the test player does not read.
        String name = EmptyNames.replaceTestCommandByObjectName(blocker);
        player.addAction(new PlayerAction("block a face-down attacker", turn,
                PhaseStep.DECLARE_BLOCKERS, "block:" + name + "$$face-down"));
    }

    /** `choice` answers `player`'s next question, if it comes by the end of `step`. */
    protected void setOptionalChoice(TestPlayer player, int turn, PhaseStep step, String choice) {
        player.addChoice(OPTIONAL + turn + ":" + step.name() + ":" + choice);
    }

    /** Stops after the preceding target if XMage offers another one. */
    protected void stopTargetingIfOffered(TestPlayer player) {
        player.addTarget(OPTIONAL_TARGET_STOP);
    }

    /** Answers the last scheduled cast's alternative-cost menu if XMage opens it. */
    protected void setCastCost(TestPlayer player, String cost) {
        lastCast(player).cost = cost;
        if (FREE_COST.equals(cost) && !watchingCastCost) {
            watchingCastCost = true;
            currentGame.getState().addAbility(new SimpleStaticAbility(Zone.ALL, new CastCostObserver()), null);
        }
    }

    private boolean watchingCastCost;

    /** Observes the selected permission before XMage consumes its recorded cost. */
    private static final class CastCostObserver extends ContinuousRuleModifyingEffectImpl {
        CastCostObserver() {
            super(Duration.EndOfGame, Outcome.Neutral, false, false);
        }

        private CastCostObserver(CastCostObserver effect) {
            super(effect);
        }

        @Override
        public CastCostObserver copy() {
            return new CastCostObserver(this);
        }

        @Override
        public boolean checksEventType(GameEvent event, Game game) {
            return event.getType() == GameEvent.EventType.CAST_SPELL && !game.isSimulation();
        }

        @Override
        public boolean applies(GameEvent event, Ability source, Game game) {
            // A permission can waive the base cost without opening the alternative-cost menu.
            if (game.getPlayer(event.getPlayerId()) instanceof VellumTestPlayer test
                    && FREE_COST.equals(test.castCost)) {
                var costs = test.getCastSourceIdManaCosts().getOrDefault(event.getSourceId(), Map.of());
                ApprovingObject approving = event.getApprovingObject();
                MageIdentifier identifier = approving == null
                        ? MageIdentifier.Default : approving.getApprovingAbility().getIdentifier();
                if (!costs.containsKey(identifier)) {
                    identifier = MageIdentifier.Default;
                }
                test.freeCast = costs.containsKey(identifier) && costs.get(identifier) == null
                        ? event.getTargetId() : null;
            }
            return false;
        }
    }

    /** Answers how many cards the last scheduled cast exiles to reduce its cost. */
    protected void setCastExileCount(TestPlayer player, int count) {
        lastCast(player).exileCount = count;
    }

    private static CastCommand lastCast(TestPlayer player) {
        List<PlayerAction> actions = player.getActions();
        int last = actions.size() - 1;
        if (actions.get(last) instanceof CastCommand cast) {
            return cast;
        }
        CastCommand cast = new CastCommand(actions.get(last));
        actions.set(last, cast);
        return cast;
    }

    /** Pays for the last scheduled cast or activation with mana of the colors `spent` names, as "White,Red". */
    protected void spendFromPool(TestPlayer player, String spent) {
        List<PlayerAction> actions = player.getActions();
        int last = actions.size() - 1;
        actions.set(last, new PoolCommand(actions.get(last), spent));
    }

    /** Replays the last scheduled cast's mana abilities and convoke, improvise or delve picks. */
    protected void setCastPayment(TestPlayer player, String method, ManaTap[] sources, ObjectTap[] objects) {
        lastCast(player).payment = new CastPayment(method, sources, objects);
    }

    /** Gives a player the counters specified by the starting position. */
    protected void setStartingCounters(TestPlayer player, CounterType type, int count) {
        // The cards are placed by execute(), so their abilities cannot affect this setup.
        Ability setup = new SimpleStaticAbility(Zone.OUTSIDE, null);
        setup.setControllerId(player.getId());
        player.addCounters(type.createInstance(count), player.getId(), setup, currentGame);
    }

    /** Sets a setup permanent's lore before the first turn begins. */
    protected void setLoreAtStart(TestPlayer player, String alias, int count) {
        ((VellumTestPlayer) player).startingLore.put(alias, count);
    }

    /**
     * Forgets, before the first turn, the mode chosen as each permanent named `name` that
     * `player` controls entered. Vellum's setup puts them on the battlefield with none chosen.
     */
    protected void clearModeAtStart(TestPlayer player, String name) {
        ((VellumTestPlayer) player).startingModes.add(
                new java.util.AbstractMap.SimpleEntry<>(player.getId(), name));
    }

    /** Removes the counters that XMage's placement gave a setup permanent through riot. */
    protected void clearPlusOneCountersAtStart(TestPlayer player, String alias) {
        ((VellumTestPlayer) player).clearStartingPlusOneCounters.add(alias);
    }

    /** Sets the aliased setup permanent's counter total without firing events. */
    protected void setCountersAtStart(TestPlayer player, String alias, CounterType type, int count) {
        ((VellumTestPlayer) player).startingCounters.put(alias, new java.util.AbstractMap.SimpleEntry<>(type, count));
    }

    /** Seeds XMage's linked exile zone and imprint list before turn 1 state-based actions. */
    protected void linkExileAtStart(TestPlayer player, String source, String... aliases) {
        ((VellumTestPlayer) player).startingLinkedExile.put(source, aliases);
    }

    /** Seeds XMage's linked exile zone with an adjusted zone key or state value before turn 1 SBAs. */
    protected void linkExileAtStartWith(
            TestPlayer player,
            String source,
            int zoneOffset,
            boolean mainCard,
            boolean saveState,
            String... aliases) {
        VellumTestPlayer p = (VellumTestPlayer) player;
        p.startingLinkedExile.put(source, aliases);
        p.startingLinkedExileOptions.put(source, new int[]{zoneOffset, mainCard ? 1 : 0, saveState ? 1 : 0});
    }

    /** Sets how many turns `player` has begun, which XMage only counts up from its first turn. */
    protected static void setTurnsBegun(Player player, int turns) {
        try {
            java.lang.reflect.Field real = TestPlayer.class.getDeclaredField("computerPlayer");
            real.setAccessible(true);
            java.lang.reflect.Field begun = mage.players.PlayerImpl.class.getDeclaredField("turns");
            begun.setAccessible(true);
            begun.setInt(real.get(player), turns);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("XMage keeps a player's turns elsewhere", e);
        }
    }

    /**
     * The scenario starts in the opening main phase, with the phase's turn-based lore action and
     * its "at the beginning of your first main phase" triggers already done.
     */
    protected void skipOpeningMainStart() {
        currentGame.getState().addAbility(new SimpleStaticAbility(Zone.ALL, new OpeningMainStart()), null);
    }

    /**
     * Stops every "at the beginning of" trigger of the steps of turn 1 that come before
     * {@code start}. XMage plays the start turn from its untap step, where Vellum's setup
     * starts at its step with the earlier ones done, so a trigger such as Verdant Force's
     * upkeep token would happen a second time.
     */
    protected void skipStepTriggersBefore(PhaseStep start) {
        // Setup already reflects the untap. An untap restriction can ask for a creature
        // even if all the setup creatures are untapped, consuming a target for a later spell.
        ((VellumTestPlayer) playerA).skipOpeningUntap = true;
        currentGame.getState().addAbility(
                new SimpleStaticAbility(Zone.ALL, new EarlierStepTriggers(start)), null);
    }

    private static final class EarlierStepTriggers extends ContinuousRuleModifyingEffectImpl {
        private final PhaseStep start;

        EarlierStepTriggers(PhaseStep start) {
            super(Duration.EndOfTurn, Outcome.Neutral, false, false);
            this.start = start;
        }

        private EarlierStepTriggers(EarlierStepTriggers effect) {
            super(effect);
            this.start = effect.start;
        }

        @Override
        public EarlierStepTriggers copy() {
            return new EarlierStepTriggers(this);
        }

        @Override
        public boolean checksEventType(GameEvent event, Game game) {
            return stepOf(event.getType()) != null;
        }

        @Override
        public boolean applies(GameEvent event, Ability source, Game game) {
            return game.getTurnNum() == 1 && stepOf(event.getType()).getIndex() < start.getIndex();
        }

        private static PhaseStep stepOf(GameEvent.EventType type) {
            switch (type) {
                case UPKEEP_STEP_PRE:
                    return PhaseStep.UPKEEP;
                case DRAW_STEP_PRE:
                    return PhaseStep.DRAW;
                case BEGIN_COMBAT_STEP_PRE:
                    return PhaseStep.BEGIN_COMBAT;
                case POSTCOMBAT_MAIN_PHASE_PRE:
                    return PhaseStep.POSTCOMBAT_MAIN;
                case END_TURN_STEP_PRE:
                    return PhaseStep.END_TURN;
                default:
                    return null;
            }
        }
    }

    private static final class OpeningMainStart extends ContinuousRuleModifyingEffectImpl {
        OpeningMainStart() {
            super(Duration.EndOfTurn, Outcome.Neutral, false, false);
        }

        private OpeningMainStart(OpeningMainStart effect) {
            super(effect);
        }

        @Override
        public OpeningMainStart copy() {
            return new OpeningMainStart(this);
        }

        @Override
        public boolean checksEventType(GameEvent event, Game game) {
            return event.getType() == GameEvent.EventType.ADD_COUNTERS
                    || event.getType() == GameEvent.EventType.PRECOMBAT_MAIN_PHASE_PRE;
        }

        @Override
        public boolean applies(GameEvent event, Ability source, Game game) {
            if (event.getType() == GameEvent.EventType.PRECOMBAT_MAIN_PHASE_PRE) {
                // XMage asks this of each ability the event would trigger
                // (`ContinuousEffects.preventedByRuleModification`).
                return game.getTurnNum() == 1;
            }
            return event.getSourceId() == null
                    && CounterType.LORE.getName().equals(event.getData())
                    && game.getTurnNum() == 1
                    && game.getTurnStepType() == PhaseStep.PRECOMBAT_MAIN
                    && game.getPhase() == game.getState().getTurn().getPhase(TurnPhase.PRECOMBAT_MAIN)
                    && game.getStep().getStepPart() == Step.StepPart.PRE;
        }
    }

    /**
     * Taps an untapped permanent named `name` that `player` controls when `step` of turn 1
     * comes, without a tap event. XMage plays turn 1 from its untap step, which untaps the
     * active player's permanents, so one the scenario starts tapped is added untapped and
     * tapped here.
     */
    protected void tapAtStart(TestPlayer player, PhaseStep step, String name) {
        runCode("tap " + name + " at the start", 1, step, player, (info, who, game) -> {
            Permanent untapped = name.startsWith("vellum_")
                    ? ((VellumTestPlayer) player).setupPermanent(name, game)
                    : controlled(who, name).stream()
                            .filter(p -> !p.isTapped())
                            .findFirst()
                            .orElse(null);
            Assert.assertNotNull(who.getName() + " controls no untapped " + name, untapped);
            untapped.setTapped(true);
        });
    }

    /**
     * Gives `player` a token of the class `tokenClass` when `step` of turn 1 comes, as one it
     * has controlled since the turn began. `addCard` places cards alone.
     */
    protected void tokenAtStart(TestPlayer player, PhaseStep step, String tokenClass, boolean tapped) {
        tokenAtStart(player, step, tokenClass, tapped, null, 0);
    }

    /**
     * The same, with `count` counters of `type` on the token, put on without events. A
     * planeswalker token of no starting loyalty has them before state-based actions are checked.
     */
    protected void tokenAtStart(TestPlayer player, PhaseStep step, String tokenClass, boolean tapped,
            CounterType type, int count) {
        // The active player has the step's first priority, and can cast before the other has any.
        runCode("create " + tokenClass + " at the start", 1, step, playerA, (info, active, game) -> {
            try {
                mage.game.permanent.token.Token token = (mage.game.permanent.token.Token) Class
                        .forName("mage.game.permanent.token." + tokenClass)
                        .getDeclaredConstructor()
                        .newInstance();
                mage.abilities.Ability source = new mage.abilities.common.SimpleStaticAbility(
                        mage.constants.Zone.ALL, (mage.abilities.effects.Effect) null);
                source.setControllerId(player.getId());
                token.putOntoBattlefield(1, game, source, player.getId(), tapped, false);
                for (java.util.UUID id : token.getLastAddedTokenIds()) {
                    java.lang.reflect.Field field = mage.game.permanent.PermanentImpl.class
                            .getDeclaredField("controlledFromStartOfControllerTurn");
                    field.setAccessible(true);
                    field.setBoolean(game.getPermanent(id), true);
                    if (type != null) {
                        game.getPermanent(id).getCounters(game).addCounter(type.createInstance(count));
                    }
                }
            } catch (ReflectiveOperationException e) {
                throw new IllegalStateException("XMage has no token " + tokenClass, e);
            }
        });
    }

    /**
     * Taps a permanent named `name` that `player` controls and gives it `count` stun counters
     * when `step` of turn 1 comes, without events. XMage puts a permanent that enters tapped
     * with stun counters onto the battlefield with them, and its untap step removes one
     * (CR 122.1d), so neither its counters nor whether it is tapped are the scenario's.
     */
    protected void stunAtStart(TestPlayer player, PhaseStep step, String name, int count) {
        runCode("stun " + name + " at the start", 1, step, player, (info, who, game) -> {
            Permanent stunned = controlled(who, name).stream()
                    .filter(p -> !p.isTapped() || p.getCounters(game).getCount(CounterType.STUN) != count)
                    .findFirst()
                    .orElse(null);
            if (stunned == null) {
                return;
            }
            stunned.setTapped(true);
            stunned.getCounters(game).remove(CounterType.STUN.getName());
            if (count > 0) {
                stunned.getCounters(game).addCounter(CounterType.STUN.createInstance(count));
            }
        });
    }

    /**
     * Untaps one tapped permanent named `name` that `owner` controls, if there is one, at the
     * first priority of `active`, the player whose turn the scenario starts in, in `step`.
     * XMage puts each setup permanent onto the battlefield with its replacement effects, so a
     * land that enters tapped starts tapped, where the scenario starts it untapped. Player
     * A's untap step untaps it; player B's does not come in the first turn.
     */
    protected void untapAtStart(TestPlayer active, TestPlayer owner, PhaseStep step, String name) {
        runCode("untap " + name + " at the start", 1, step, active, (info, who, game) -> {
            controlled(owner, name).stream()
                    .filter(Permanent::isTapped)
                    .findFirst()
                    .ifPresent(tapped -> tapped.setTapped(false));
        });
    }

    /** Marks one non-sick permanent named `name` that `owner` controls as summoning-sick. */
    protected void sickAtStart(TestPlayer active, TestPlayer owner, PhaseStep step, String name) {
        runCode("mark " + name + " summoning sick at the start", 1, step, active, (info, who, game) -> {
            Permanent perm = controlled(owner, name).stream()
                    .filter(p -> !p.hasSummoningSickness())
                    .findFirst()
                    .orElse(null);
            Assert.assertNotNull(owner.getName() + " controls no non-sick " + name, perm);
            try {
                java.lang.reflect.Field field =
                        mage.game.permanent.PermanentImpl.class.getDeclaredField("controlledFromStartOfControllerTurn");
                field.setAccessible(true);
                field.setBoolean(perm, false);
            } catch (ReflectiveOperationException e) {
                throw new RuntimeException(e);
            }
        });
    }

    /**
     * Unlocks doors of one Room named `name` that `owner` controls and that has both locked, at
     * the first priority of `active` in `step`, without the events of unlocking one: the
     * scenario starts with them unlocked, so no ability triggers.
     */
    protected void doorsAtStart(
            TestPlayer active, TestPlayer owner, PhaseStep step, String name, boolean left, boolean right) {
        runCode("unlock doors of " + name + " at the start", 1, step, active, (info, who, game) -> {
            Permanent room = controlled(owner, name).stream()
                    .filter(p -> !p.isLeftDoorUnlocked() && !p.isRightDoorUnlocked())
                    .findFirst()
                    .orElse(null);
            Assert.assertNotNull(owner.getName() + " controls no locked " + name, room);
            setDoor(room, "leftHalfUnlocked", left);
            setDoor(room, "rightHalfUnlocked", right);
            for (Ability ability : room.getAbilities(game)) {
                if (ability instanceof mage.abilities.common.RoomAbility) {
                    ((mage.abilities.common.RoomAbility) ability).restoreUnlockedStats(
                            game, (mage.game.permanent.PermanentImpl) room);
                    break;
                }
            }
            game.applyEffects();
        });
    }

    private static void setDoor(Permanent room, String door, boolean unlocked) {
        try {
            java.lang.reflect.Field field = mage.game.permanent.PermanentImpl.class.getDeclaredField(door);
            field.setAccessible(true);
            field.setBoolean(room, unlocked);
        } catch (ReflectiveOperationException e) {
            throw new RuntimeException(e);
        }
    }

    /**
     * The card `permanent` is a Room of, whose name a scenario calls it by whichever doors are
     * unlocked (CR 709.5): of what it copies, if it is a copy.
     */
    private static mage.cards.RoomCard roomCard(Permanent permanent) {
        MageObject copied = permanent.isCopy() ? permanent.getCopyFrom() : null;
        Card card = copied instanceof Card ? ((Card) copied).getMainCard() : currentGame.getCard(permanent.getId());
        return card instanceof mage.cards.RoomCard ? (mage.cards.RoomCard) card : null;
    }

    /**
     * Whether `permanent` goes by `name` in a scenario: its own name, or for a face-down
     * permanent, which has none (CR 708.2a), or one whose name an effect set (CR 612.8), its
     * card's.
     */
    private static boolean named(Permanent permanent, String name, Set<String> namesSet) {
        if (permanent.getName().equals(name)) {
            return true;
        }
        mage.cards.RoomCard room = name.contains(" // ") ? roomCard(permanent) : null;
        if (room != null && room.getName().equals(name) && !permanent.isFaceDown(currentGame)) {
            return true;
        }
        Card card = currentGame.getCard(permanent.getId());
        return (permanent.isFaceDown(currentGame) || namesSet.contains(permanent.getName()))
                && card != null && card.getName().equals(name);
    }

    /** Says that an effect of this scenario gives a permanent the name `name`. */
    protected void nameSetByEffect(String name) {
        namesSet.add(name);
    }

    /** The permanents named `name` that `controller` controls, in the order they entered. */
    private List<Permanent> controlled(Player controller, String name) {
        return currentGame.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.isControlledBy(controller.getId()) && named(p, name, namesSet))
                .collect(Collectors.toList());
    }

    private Permanent first(Player controller, String name) {
        List<Permanent> found = controlled(controller, name);
        Assert.assertFalse(controller.getName() + " controls no " + name, found.isEmpty());
        return found.get(0);
    }

    /** How many cards `owner` owns on the battlefield: all of them, or those named `name`. */
    protected void assertCastAvailable(Player player, Zone zone, String name, boolean expected) {
        boolean offered = ((VellumTestPlayer) player).canCastFrom(zone, name, currentGame);
        Assert.assertEquals(name + " cast available from " + zone, expected, offered);
    }

    /**
     * Whether `player` may activate an ability, other than a mana ability, of a permanent named
     * `name` they control, or of a card of that name in their hand, graveyard or exile.
     */
    protected void assertActivationAvailable(Player player, String name, boolean expected) {
        boolean offered = ((VellumTestPlayer) player).canActivateOn(name, currentGame);
        Assert.assertEquals(name + " activation available", expected, offered);
    }

    protected void assertOwnedOnBattlefield(Player owner, String name, int count) {
        long found = currentGame.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.isOwnedBy(owner.getId()) && (name == null || named(p, name, namesSet)))
                .count();
        Assert.assertEquals("(Battlefield) " + owner.getName() + " owns " + name, count, found);
    }

    /**
     * Counts as XMage does, by a permanent's name now or a test alias, and also by the other
     * names {@link #named} knows, such as the card of a face-down permanent.
     */
    @Override
    public void assertPermanentCount(Player player, String cardName, int count) throws AssertionError {
        Assert.assertNotEquals("", cardName);
        String wanted = mage.constants.EmptyNames.replaceTestCommandByObjectName(cardName);
        long found = currentGame.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.isControlledBy(player.getId())
                        && (((TestPlayer) player).hasObjectTargetNameOrAlias(p, wanted)
                                || named(p, wanted, namesSet)))
                .count();
        Assert.assertEquals("(Battlefield) " + player.getName() + " controls " + cardName, count, found);
    }

    protected void assertTappedControlled(Player controller, String name, int count) {
        long found = controlled(controller, name).stream().filter(Permanent::isTapped).count();
        Assert.assertEquals("tapped " + name + " of " + controller.getName(), count, found);
    }

    /**
     * Whether `ability` is an activated mana ability. XMage makes an exhaust ability that adds
     * mana an ordinary activated ability, though it has no target, could add mana and is not a
     * loyalty ability (see CR 605.1a).
     */
    private static boolean isManaAbility(Ability ability) {
        return ability.getZone().match(Zone.BATTLEFIELD)
                && (ability instanceof ActivatedManaAbilityImpl
                        || ability instanceof ExhaustAbility && ability.getTargets().isEmpty()
                                && ability.getEffects().stream().anyMatch(ManaEffect.class::isInstance));
    }

    /**
     * How many of the permanents `controller` controls that have a mana ability are tapped.
     * Vellum records it only while each of them makes one mana for a tap, so it is the same
     * whichever of them XMage chose to pay a cost with.
     */
    protected void assertTappedManaSources(Player controller, int count) {
        long found = currentGame.getBattlefield().getAllActivePermanents().stream()
                .filter(p -> p.isControlledBy(controller.getId()) && p.isTapped())
                .filter(p -> p.getAbilities(currentGame).stream().anyMatch(VellumScenarioTest::isManaAbility))
                .count();
        Assert.assertEquals("tapped mana sources of " + controller.getName(), count, found);
    }

    protected void assertFaceDownControlled(Player controller, String name, int count) {
        long found = controlled(controller, name).stream().filter(p -> p.isFaceDown(currentGame)).count();
        Assert.assertEquals("face-down " + name + " of " + controller.getName(), count, found);
    }

    protected void assertAttackingControlled(Player controller, String name, int count) {
        long found = controlled(controller, name).stream().filter(Permanent::isAttacking).count();
        Assert.assertEquals("attacking " + name + " of " + controller.getName(), count, found);
    }

    /** The first permanent named `name` that `controller` controls and is a token, or a card. */
    protected void assertPt(Player controller, String name, boolean token, int power, int toughness) {
        Permanent permanent = controlled(controller, name).stream()
                .filter(p -> (p instanceof PermanentToken) == token)
                .findFirst()
                .orElse(null);
        Assert.assertNotNull(controller.getName() + " controls no " + name + (token ? " token" : " card"), permanent);
        Assert.assertEquals("power of " + name, power, permanent.getPower().getValue());
        Assert.assertEquals("toughness of " + name, toughness, permanent.getToughness().getValue());
    }

    protected void assertCreature(Player controller, String name, boolean creature) {
        Assert.assertEquals(name + " is a creature", creature, first(controller, name).isCreature(currentGame));
    }

    /**
     * The first object named `name` in `zone` has exactly the colors `colors`, white first: a
     * permanent `player` controls, a spell they control on the stack, or a card they own anywhere
     * else.
     */
    protected void assertColorsIn(Player player, Zone zone, String name, String... colors) {
        Assert.assertEquals("colors of " + name + " in " + zone, Arrays.asList(colors),
                colorNames(objectIn(player, zone, name).getColor(currentGame)));
    }

    private static List<String> colorNames(ObjectColor color) {
        List<String> names = new ArrayList<>();
        if (color.isWhite()) {
            names.add("White");
        }
        if (color.isBlue()) {
            names.add("Blue");
        }
        if (color.isBlack()) {
            names.add("Black");
        }
        if (color.isRed()) {
            names.add("Red");
        }
        if (color.isGreen()) {
            names.add("Green");
        }
        return names;
    }

    /**
     * The first object named `name` in `zone`, found as by {@link #assertColorsIn}, has this power
     * and toughness: off the battlefield, what a characteristic-defining ability defines there.
     */
    protected void assertPtIn(Player player, Zone zone, String name, int power, int toughness) {
        MageObject object = objectIn(player, zone, name);
        Assert.assertEquals("power of " + name + " in " + zone, power, object.getPower().getValue());
        Assert.assertEquals("toughness of " + name + " in " + zone, toughness, object.getToughness().getValue());
    }

    private MageObject objectIn(Player player, Zone zone, String name) {
        List<? extends MageObject> found;
        switch (zone) {
            case BATTLEFIELD:
                return first(player, name);
            case STACK:
                found = currentGame.getStack().stream()
                        .filter(o -> o instanceof Spell && o.isControlledBy(player.getId()))
                        .collect(Collectors.toList());
                break;
            case HAND:
                found = new ArrayList<>(player.getHand().getCards(currentGame));
                break;
            case GRAVEYARD:
                found = new ArrayList<>(player.getGraveyard().getCards(currentGame));
                break;
            case LIBRARY:
                found = player.getLibrary().getCards(currentGame);
                break;
            default:
                found = currentGame.getExile().getAllCards(currentGame).stream()
                        .filter(c -> c.isOwnedBy(player.getId()))
                        .collect(Collectors.toList());
        }
        return found.stream()
                .filter(o -> o.getName().equals(name))
                .findFirst()
                .orElseThrow(() -> new AssertionError(player.getName() + " has no " + name + " in " + zone));
    }

    /** The permanents `player` controls that a snapshot calls `name`, or the face-down ones. */
    private static Stream<Permanent> snapshotPermanents(Set<String> namesSet, Player player, String name) {
        return currentGame.getBattlefield().getAllActivePermanents(player.getId()).stream()
                .filter(p -> name == null ? p.isFaceDown(currentGame)
                        : !p.isFaceDown(currentGame) && named(p, name, namesSet));
    }

    protected MageObject snapshotObject(Player player, Zone zone, String name, int index) {
        return snapshotObject(namesSet, player, zone, name, index);
    }

    private static MageObject snapshotObject(
            Set<String> namesSet, Player player, Zone zone, String name, int index) {
        Stream<? extends MageObject> objects = zone == Zone.BATTLEFIELD
                ? snapshotPermanents(namesSet, player, name)
                : player.getGraveyard().getCards(currentGame).stream().filter(card -> card.getName().equals(name));
        return objects.skip(index).findFirst().orElseThrow(() -> new AssertionError(
                player.getName() + " has no " + (name == null ? "face-down permanent" : name)
                        + " in " + zone + " at index " + index));
    }

    protected void assertPermanentManaValue(MageObject object, int expected) {
        Permanent permanent = (Permanent) object;
        Assert.assertEquals("mana value of " + permanent.getName(), expected, permanent.getManaValue());
    }

    // Vellum's keyword flags have these XMage ability classes. Other abilities are outside
    // the snapshot's vocabulary, including the intrinsic mana abilities of basic land types.
    private static final Map<String, Class<? extends Ability>> SNAPSHOT_KEYWORDS = new HashMap<>();
    static {
        SNAPSHOT_KEYWORDS.put("FIRST_STRIKE", FirstStrikeAbility.class);
        SNAPSHOT_KEYWORDS.put("DOUBLE_STRIKE", DoubleStrikeAbility.class);
        SNAPSHOT_KEYWORDS.put("BANDING", BandingAbility.class);
        SNAPSHOT_KEYWORDS.put("MENACE", MenaceAbility.class);
        SNAPSHOT_KEYWORDS.put("FLYING", FlyingAbility.class);
        SNAPSHOT_KEYWORDS.put("SHADOW", ShadowAbility.class);
        SNAPSHOT_KEYWORDS.put("ASCEND", mage.abilities.keyword.AscendAbility.class);
        SNAPSHOT_KEYWORDS.put("STORIED", mage.abilities.keyword.StoriedAbility.class);
        SNAPSHOT_KEYWORDS.put("REACH", ReachAbility.class);
        SNAPSHOT_KEYWORDS.put("VIGILANCE", VigilanceAbility.class);
        SNAPSHOT_KEYWORDS.put("FLASH", FlashAbility.class);
        SNAPSHOT_KEYWORDS.put("HASTE", HasteAbility.class);
        SNAPSHOT_KEYWORDS.put("DELVE", DelveAbility.class);
        SNAPSHOT_KEYWORDS.put("CONVOKE", ConvokeAbility.class);
        SNAPSHOT_KEYWORDS.put("IMPROVISE", mage.abilities.keyword.ImproviseAbility.class);
        SNAPSHOT_KEYWORDS.put("TRAMPLE", TrampleAbility.class);
        SNAPSHOT_KEYWORDS.put("TRAMPLE_OVER_PLANESWALKERS", TrampleOverPlaneswalkersAbility.class);
        SNAPSHOT_KEYWORDS.put("LIFELINK", LifelinkAbility.class);
        SNAPSHOT_KEYWORDS.put("DEATHTOUCH", DeathtouchAbility.class);
        SNAPSHOT_KEYWORDS.put("INDESTRUCTIBLE", IndestructibleAbility.class);
        SNAPSHOT_KEYWORDS.put("SHROUD", ShroudAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF", HexproofAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_BLACK", HexproofFromBlackAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_BLUE", HexproofFromBlueAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_GREEN", HexproofFromGreenAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_INSTANTS", HexproofFromInstantsAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_MONOCOLORED", HexproofFromMonocoloredAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_MULTICOLORED", HexproofFromMulticoloredAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_PLANESWALKERS", HexproofFromPlaneswalkersAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_RED", HexproofFromRedAbility.class);
        SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_WHITE", HexproofFromWhiteAbility.class);
        // XMage has one ability for "from artifacts, creatures, and enchantments".
        for (String type : new String[] {"ARTIFACTS", "CREATURES", "ENCHANTMENTS"}) {
            SNAPSHOT_KEYWORDS.put("HEXPROOF_FROM_" + type,
                    mage.abilities.keyword.HexproofFromArtifactsCreaturesAndEnchantments.class);
        }
        SNAPSHOT_KEYWORDS.put("CHANGELING", ChangelingAbility.class);
        SNAPSHOT_KEYWORDS.put("DEVOID", DevoidAbility.class);
        SNAPSHOT_KEYWORDS.put("PHASING", mage.abilities.keyword.PhasingAbility.class);
        SNAPSHOT_KEYWORDS.put("PLAINSWALK", PlainswalkAbility.class);
        SNAPSHOT_KEYWORDS.put("ISLANDWALK", IslandwalkAbility.class);
        SNAPSHOT_KEYWORDS.put("SWAMPWALK", SwampwalkAbility.class);
        SNAPSHOT_KEYWORDS.put("MOUNTAINWALK", MountainwalkAbility.class);
        SNAPSHOT_KEYWORDS.put("FORESTWALK", ForestwalkAbility.class);
        SNAPSHOT_KEYWORDS.put("FLANKING", mage.abilities.keyword.FlankingAbility.class);
        SNAPSHOT_KEYWORDS.put("DEFENDER", DefenderAbility.class);
        SNAPSHOT_KEYWORDS.put("FEAR", FearAbility.class);
        SNAPSHOT_KEYWORDS.put("INTIMIDATE", IntimidateAbility.class);
        SNAPSHOT_KEYWORDS.put("SKULK", SkulkAbility.class);
        SNAPSHOT_KEYWORDS.put("HORSEMANSHIP", HorsemanshipAbility.class);
        SNAPSHOT_KEYWORDS.put("INFECT", mage.abilities.keyword.InfectAbility.class);
        SNAPSHOT_KEYWORDS.put("WITHER", mage.abilities.keyword.WitherAbility.class);
        SNAPSHOT_KEYWORDS.put("DECAYED", mage.abilities.keyword.DecayedAbility.class);
        SNAPSHOT_KEYWORDS.put("READ_AHEAD", mage.abilities.keyword.ReadAheadAbility.class);
    }

    private static Set<String> snapshotNames(String names) {
        return names.isEmpty() ? Collections.emptySet() : new HashSet<>(Arrays.asList(names.split("[|]")));
    }

    /** The state a snapshot expects of one of several permanents (assertPermanentStates). */
    protected static final class ExpectedPermanent {
        final Player player;
        final String name;
        final int index;
        /** The place of its host among the expected permanents, or -1 when `host` is its ID. */
        final int hostPlace;
        final String colors;
        final String types;
        final String subtypes;
        final String keywords;
        final boolean allCreatureTypes;
        final boolean allNonbasicLandTypes;
        final int damage;
        final UUID host;
        final Integer power;
        final Integer toughness;

        ExpectedPermanent(Player player, String name, int index, int hostPlace, String colors,
                String types, String subtypes, String keywords, boolean allCreatureTypes, int damage,
                UUID host, Integer power, Integer toughness) {
            this(player, name, index, hostPlace, colors, types, subtypes, keywords,
                    allCreatureTypes, damage, host, power, toughness, false);
        }

        ExpectedPermanent(Player player, String name, int index, int hostPlace, String colors,
                String types, String subtypes, String keywords, boolean allCreatureTypes, int damage,
                UUID host, Integer power, Integer toughness, boolean allNonbasicLandTypes) {
            this.player = player;
            this.name = name;
            this.index = index;
            this.hostPlace = hostPlace;
            this.colors = colors;
            this.types = types;
            this.subtypes = subtypes;
            this.keywords = keywords;
            this.allCreatureTypes = allCreatureTypes;
            this.allNonbasicLandTypes = allNonbasicLandTypes;
            this.damage = damage;
            this.host = host;
            this.power = power;
            this.toughness = toughness;
        }

        private String label() {
            return player.getName() + "'s " + (name == null ? "face-down permanent" : name);
        }
    }

    /**
     * Each player's permanents of each name in `expected` are exactly the expected ones, in
     * whatever order XMage holds them ({@link SnapshotMatcher}).
     */
    protected void assertPermanentStates(ExpectedPermanent... expected) {
        List<ExpectedPermanent> wanted = Arrays.asList(expected);
        Map<String, List<Permanent>> named = new java.util.LinkedHashMap<>();
        for (ExpectedPermanent e : wanted) {
            named.computeIfAbsent(e.label(), label ->
                    snapshotPermanents(namesSet, e.player, e.name).collect(Collectors.toList()));
        }
        named.forEach((label, found) -> Assert.assertEquals("number of " + label,
                wanted.stream().filter(e -> e.label().equals(label)).count(), found.size()));
        List<Permanent> actual = named.values().stream().flatMap(List::stream).collect(Collectors.toList());
        int[] hosts = wanted.stream().mapToInt(e -> e.hostPlace).toArray();
        if (SnapshotMatcher.match(wanted, actual,
                (e, p) -> named.get(e.label()).contains(p) && hasState(p, e),
                hosts, Permanent::getId, Permanent::getAttachedTo) != null) {
            return;
        }
        // Say what differs, for a state that no permanent has if there is one.
        for (ExpectedPermanent e : wanted) {
            List<Permanent> found = named.get(e.label());
            if (found.stream().noneMatch(p -> hasState(p, e))) {
                assertState(found.get(e.index), e);
            }
        }
        throw new AssertionError("no pairing gives each permanent its expected state and attachment: "
                + String.join(", ", named.keySet()));
    }

    private boolean hasState(Permanent permanent, ExpectedPermanent expected) {
        try {
            assertState(permanent, expected);
            return true;
        } catch (AssertionError different) {
            return false;
        }
    }

    /** Checks `permanent` against `e`, except which of the expected permanents is its host. */
    private void assertState(Permanent permanent, ExpectedPermanent e) {
        UUID host = e.hostPlace < 0 ? e.host : permanent.getAttachedTo();
        assertPermanentState(permanent, e.colors, e.types, e.subtypes, e.keywords,
                e.allCreatureTypes, e.damage, host, e.power, e.toughness, e.allNonbasicLandTypes);
    }

    protected void assertPermanentState(Permanent permanent, String colors, String types,
            String subtypes, String keywords, boolean allCreatureTypes, int damage,
            UUID host, Integer power, Integer toughness) {
        assertPermanentState(permanent, colors, types, subtypes, keywords, allCreatureTypes,
                damage, host, power, toughness, false);
    }

    protected void assertPermanentState(Permanent permanent, String colors, String types,
            String subtypes, String keywords, boolean allCreatureTypes, int damage,
            UUID host, Integer power, Integer toughness, boolean allNonbasicLandTypes) {
        String name = permanent.getName();
        assertCharacteristics(permanent, currentGame, name, colors, types, subtypes,
                allCreatureTypes, allNonbasicLandTypes);
        Set<String> actualKeywords = SNAPSHOT_KEYWORDS.entrySet().stream()
                .filter(entry -> permanent.getAbilities(currentGame).stream().anyMatch(entry.getValue()::isInstance))
                .map(Map.Entry::getKey).collect(Collectors.toSet());
        // XMage's class for this ability is private to the card, so it is known by its text.
        if (permanent.getAbilities(currentGame).stream().anyMatch(ability ->
                ability instanceof mage.abilities.keyword.HexproofBaseAbility
                        && ability.getRule().equals("hexproof from activated and triggered abilities"))) {
            actualKeywords.add("HEXPROOF_FROM_ABILITIES");
        }
        // "Hexproof from each color" is one XMage ability, and Vellum has one keyword per color.
        if (permanent.getAbilities(currentGame).stream()
                .anyMatch(mage.abilities.keyword.HexproofFromEachColorAbility.class::isInstance)) {
            for (String color : java.util.List.of("WHITE", "BLUE", "BLACK", "RED", "GREEN")) {
                actualKeywords.add("HEXPROOF_FROM_" + color);
            }
        }
        // A landwalk of a type chosen as something entered is XMage's generic landwalk, which
        // keeps the type it was given under the permanent's own id.
        Object walked = currentGame.getState().getValue(permanent.getId() + "_landwalk_type");
        if (walked != null && permanent.getAbilities(currentGame).stream()
                .anyMatch(ability -> ability.getClass() == mage.abilities.keyword.LandwalkAbility.class)) {
            String walk = walked.toString().toUpperCase() + "WALK";
            if (SNAPSHOT_KEYWORDS.containsKey(walk)) {
                actualKeywords.add(walk);
            }
        }
        // "~ is every creature type" says in words what changeling does. XMage builds both from one
        // class, and only the ability's text tells them apart.
        if (permanent.getAbilities(currentGame).stream()
                .filter(mage.abilities.keyword.ChangelingAbility.class::isInstance)
                .noneMatch(ability -> ability.getRule().toLowerCase().startsWith("changeling"))) {
            actualKeywords.remove("CHANGELING");
        }
        Assert.assertEquals("keywords of " + name, snapshotNames(keywords), actualKeywords);
        Assert.assertEquals("damage marked on " + name, damage, permanent.getDamage());
        Assert.assertEquals("attachment on " + name, host, permanent.getAttachedTo());
        assertPowerToughness(permanent, name, power, toughness);
    }

    private static void assertCharacteristics(MageObject object, Game game, String name,
            String colors, String types, String subtypes, boolean allCreatureTypes) {
        assertCharacteristics(object, game, name, colors, types, subtypes, allCreatureTypes, false);
    }

    private static void assertCharacteristics(MageObject object, Game game, String name,
            String colors, String types, String subtypes, boolean allCreatureTypes,
            boolean allNonbasicLandTypes) {
        Assert.assertEquals("colors of " + name, snapshotNames(colors),
                new HashSet<>(colorNames(object.getColor(game))));
        Assert.assertEquals("types of " + name, snapshotNames(types),
                object.getCardType(game).stream().map(Enum::name).collect(Collectors.toSet()));
        Assert.assertEquals("has every creature type: " + name, allCreatureTypes,
                object.isAllCreatureTypes(game));
        Assert.assertEquals("has every nonbasic land type: " + name, allNonbasicLandTypes,
                object.isAllNonbasicLandTypes(game));
        Set<String> expectedSubtypes = snapshotNames(subtypes);
        Assert.assertEquals("subtypes of " + name, expectedSubtypes,
                object.getSubtype(game).stream()
                        .filter(subtype -> !allCreatureTypes || !SubType.getCreatureTypes().contains(subtype))
                        .filter(subtype -> !allNonbasicLandTypes || !SubType.getNonbasicLandTypes().contains(subtype))
                        .map(SubType::toString)
                        // "Kithkin" is this harness's stand-in for Vellum's "Another creature type",
                        // which has no bit in Vellum's game subtype set.
                        .filter(subtype -> expectedSubtypes.contains("Kithkin") || !subtype.equals("Kithkin"))
                        .collect(Collectors.toSet()));
    }

    private static void assertPowerToughness(MageObject object, String name, Integer power, Integer toughness) {
        if (power != null) {
            Assert.assertEquals("power of " + name, power.intValue(), object.getPower().getValue());
            Assert.assertEquals("toughness of " + name, toughness.intValue(), object.getToughness().getValue());
        }
    }

    protected void assertStackObject(int depth, Player controller, String name, boolean spell) {
        StackObject item = currentGame.getStack().stream().skip(depth).findFirst()
                .orElseThrow(() -> new AssertionError("empty stack at depth " + depth + ": expected " + name));
        Assert.assertEquals("is a spell at stack depth " + depth, spell, item instanceof Spell);
        Assert.assertTrue("controller of " + name + " on the stack", item.isControlledBy(controller.getId()));
        MageObject source = item instanceof Spell ? item : item.getStackAbility().getSourceObject(currentGame);
        Assert.assertEquals("name at stack depth " + depth, name, source == null ? null : source.getName());
    }

    protected void assertSpellState(int depth, String colors, String types, String subtypes,
            boolean allCreatureTypes, int manaValue, Integer power, Integer toughness) {
        StackObject item = currentGame.getStack().stream().skip(depth).findFirst()
                .orElseThrow(() -> new AssertionError("empty stack at depth " + depth + ": expected a spell"));
        if (!(item instanceof Spell spell)) {
            throw new AssertionError("expected a spell at stack depth " + depth + ", found " + item.getName());
        }
        boolean faceDown = spell.isFaceDown(currentGame);
        String name = (faceDown ? "face-down spell" : spell.getName()) + " at stack depth " + depth;
        // XMage's face-down view supplies the 2/2 body and hides the printed characteristics.
        MageObject characteristics = faceDown ? spell.getSpellAbility().getCharacteristics(currentGame) : spell;
        assertCharacteristics(characteristics, faceDown ? null : currentGame, name,
                colors, types, subtypes, allCreatureTypes);
        Assert.assertEquals("mana value of " + name, manaValue, spell.getManaValue());
        assertPowerToughness(characteristics, name, power, toughness);
    }

    protected void assertPool(Player player, int... amounts) {
        ManaType[] colors = {ManaType.WHITE, ManaType.BLUE, ManaType.BLACK, ManaType.RED,
                ManaType.GREEN, ManaType.COLORLESS};
        for (int i = 0; i < colors.length; i++) {
            // The snapshot includes mana with spending restrictions, as a single-color assertion does.
            assertManaPool(player, colors[i], amounts[i]);
        }
    }

    protected void assertSubtype(Player controller, String name, SubType subtype, boolean has) {
        Assert.assertFalse(controller.getName() + " controls no " + name, controlled(controller, name).isEmpty());
        boolean found = controlled(controller, name).stream().anyMatch(p -> p.hasSubtype(subtype, currentGame));
        Assert.assertEquals(name + " has subtype " + subtype, has, found);
    }

    protected void assertMonstrous(Player controller, String name, boolean monstrous) {
        Assert.assertEquals(name + " is monstrous", monstrous, first(controller, name).isMonstrous());
    }

    protected void assertCountersOn(Player controller, String name, CounterType type, int count) {
        int found = first(controller, name).getCounters(currentGame).getCount(type);
        Assert.assertEquals(type.getName() + " counters on " + name, count, found);
    }

    protected void assertDesignation(Player player, mage.designations.DesignationType type, boolean held) {
        // The game, not the player, remembers who holds one that only a single player has.
        boolean holds = type == mage.designations.DesignationType.THE_MONARCH
                ? player.getId().equals(currentGame.getMonarchId())
                : type == mage.designations.DesignationType.THE_INITIATIVE
                        ? player.getId().equals(currentGame.getInitiativeId())
                        : player.hasDesignation(type);
        Assert.assertEquals(type + " for " + player.getName(), held, holds);
    }

    protected void assertPlayerCounters(Player player, CounterType type, long count) {
        Assert.assertEquals(type.getName() + " counters on " + player.getName(), count,
                player.getCountersCount(type));
    }

    protected void assertStackSize(int count) {
        Assert.assertEquals("stack size", count, currentGame.getStack().size());
    }

    /** The top cards of `player`'s library, top first. */
    protected void assertLibraryTop(Player player, String... top) {
        List<String> found = player.getLibrary().getTopCards(currentGame, top.length).stream()
                .map(Card::getName)
                .collect(Collectors.toList());
        Assert.assertEquals("top of " + player.getName() + "'s library", Arrays.asList(top), found);
    }

    /** How many cards `player`'s command zone holds, all of them or those named `name` (CR 408.1). */
    protected void assertCommandCount(Player player, String name, int count) {
        long found = currentGame.getState().getCommand().stream()
                .filter(object -> object.getControllerId().equals(player.getId()))
                .filter(object -> name == null || name.equals(object.getName()))
                .count();
        Assert.assertEquals("command zone of " + player.getName(), count, found);
    }

    /** The combat damage `victim` has been dealt by `owner`'s commander (CR 903.10a). */
    protected void assertCommanderDamage(Player victim, Player owner, int damage) {
        int found = 0;
        for (UUID commander : currentGame.getCommandersIds(owner,
                mage.constants.CommanderCardType.COMMANDER_OR_OATHBREAKER, false)) {
            mage.watchers.common.CommanderInfoWatcher watcher = currentGame.getState()
                    .getWatcher(mage.watchers.common.CommanderInfoWatcher.class, commander);
            if (watcher != null) {
                found += watcher.getDamageToPlayer().getOrDefault(victim.getId(), 0);
            }
        }
        Assert.assertEquals("commander damage to " + victim.getName() + " from " + owner.getName(), damage, found);
    }

    /** Whether `player` has left the game (CR 800.4). */
    protected void assertLeftGame(Player player, boolean left) {
        Assert.assertEquals(player.getName() + " left the game", left, player.hasLeft());
    }
}
