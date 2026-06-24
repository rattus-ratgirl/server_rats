# Server Rats - Domain Model

## Purpose

This document defines the core domain model for the Server Rats MVP.

The domain model describes the game concepts independently of Discord, persistence, command handling, and presentation
text.

## Domain Boundary

The domain layer owns:

- rat identity;
- rat ownership;
- rat personality;
- rat mood;
- rat state;
- rat actions;
- bond/progression rules.

The domain layer MUST NOT depend on Discord types, database types, or command framework types.

## Core Invariants

- Rats MUST NOT die.
- Rats MUST NOT become sick.
- Rats MUST NOT suffer neglect.
- User inactivity MUST NOT punish the rat.
- Users MUST NOT be able to perform cruel, abusive, or hostile actions toward rats.
- A rat MUST belong to exactly one user.
- A rat MUST have exactly one current mood.
- A rat’s genome MUST remain stable after adoption unless a future explicit mutation system is introduced.

## Entity: Rat

### Purpose

`Rat` represents a user’s active pet rat. The same rat is shared across every guild in which the user interacts with
Server Rats.

### Fields

- `id`
- `owner_user_id`
- `name`
- `created_at`
- `genome`
- `state`
- `bond`

### Invariants

- `name` MUST NOT be empty.
- `owner_user_id` MUST identify the ownership scope.
- A user MAY own one active rat across all guilds.
- Guild membership MUST NOT be part of rat identity or ownership.
- A rat MUST always have a valid genome.
- A rat MUST always have a valid state.

### Out of Scope

- `Rat` MUST NOT store Discord message content.
- `Rat` MUST NOT contain command handling logic.
- `Rat` MUST NOT contain persistence mapping logic.

## Persistence Metadata

The persisted rat record MUST include the guild ID where the rat was created.

The creation guild ID:

- records provenance only;
- MUST NOT be part of the `Rat` domain entity;
- MUST NOT scope rat ownership;
- MUST NOT prevent the owner from using the same rat in other guilds.

## Value Object: RatGenome

### Purpose

`RatGenome` describes the rat’s stable personality.

Genome values influence mood tendencies and action outcomes, but they MUST NOT create bad or punitive rats.

### Fields

The MVP genome contains:

- `cuddliness`
- `curiosity`
- `playfulness`
- `boldness`
- `mischief`

Each value SHOULD be represented as a bounded numeric value between `0.0` and `1.0`.

### Trait Meanings

- `cuddliness` describes warmth, softness, affection, and enjoyment of contact.
- `curiosity` describes sniffing, investigating, exploring, and interest in objects or places.
- `playfulness` describes energy, movement, games, toys, and silly behaviour.
- `boldness` describes confidence, tiny heroism, and willingness to charge into things.
- `mischief` describes harmless schemes, stealing, hiding, defiance, and suspicious little choices.

### Invariants

- All genome values MUST remain within the valid bounded range.
- High values MUST be charming or interesting, not morally bad.
- A genome value MUST NOT imply suffering, cruelty, neglect, or user failure.

## Enum: RatMood

### Purpose

`RatMood` describes the rat’s current emotional presentation.

Mood is descriptive and flavourful. It is not a punishment state.

### Values

- `calm`
- `playful`
- `curious`
- `smug`
- `sleepy`
- `fussy`

### Invariants

- A rat MUST have exactly one current mood.
- Mood MUST NOT represent illness, injury, hunger, abandonment, neglect, or distress.
- Mood MAY change after explicit rat interactions.
- Mood MAY drift back toward a safe baseline over time.

## Enum: RatAction

### Purpose

`RatAction` represents an explicit user interaction that may change rat state.

### Values

- `pet`
- `play`
- `treat`
- `explore`

### Invariants

- All actions MUST be safe and non-hostile.
- No action MAY harm the rat.
- No action MAY punish the user for inactivity.

### Notes

- `profile` is a command, not a domain action, because it does not change rat state.
- `rename` is a command that changes identity metadata, not a rat interaction action.

## Value Object: RatState

### Purpose

`RatState` describes mutable gameplay state.

### Fields

The MVP state SHOULD include:

- `mood`
- `energy`
- `comfort`
- `enrichment`

### Invariants

- State values MUST remain within 'safe' bounds; that is, low state values MUST NOT imply suffering.
- Inactivity MUST NOT reduce state into a harmful or punitive condition.
- State MAY drift toward a safe baseline over time.

## Value Object: Bond

### Purpose

`Bond` represents gentle long-term attachment/progression between a user and their rat.

### Fields

The MVP bond model SHOULD include:

- `points`
- optional derived `level`

### Invariants

- Bond MAY increase through interactions.
- Bond MUST NOT decrease as punishment for inactivity.
- Bond MUST NOT be competitive.
- Bond MUST NOT require daily streaks.

## Domain Operation: Adopt Rat

### Input

- `owner_user_id`
- `name`
- generated or supplied `RatGenome`

### Output

A new `Rat`.

### Rules

- Adoption MUST create a rat with valid identity, genome, state, and bond.
- Adoption MUST NOT allow more than one active rat for the same user across all guilds.
- Persistence MUST record the guild ID where adoption occurred as creation metadata.
- Initial state SHOULD be safe, calm, and positive.

## Domain Operation: Apply Rat Action

### Input

- current `Rat`
- `RatAction`
- current time, if needed for cooldowns or drift

### Output

An action outcome containing:

- updated rat state;
- optional bond change;
- optional item or observation;
- response key or response category.

### Rules

- Applying an action MAY change mood, energy, comfort, enrichment, or bond.
- Applying an action MUST keep state within safe bounds.
- Applying an action MUST NOT create illness, injury, death, neglect, or distress.
- Applying an action SHOULD be deterministic enough to test.
- Randomness, if used, SHOULD be injected rather than hidden globally.

## Domain Operation: Rename Rat

### Input

- current `Rat`
- new name

### Output

Updated `Rat`.

### Rules

- The new name MUST NOT be empty.
- The rename operation MUST NOT change genome, state, or bond.

## Relationship Summary

A `Rat` has one `RatGenome`.
A `Rat` has one `RatState`.
A `Rat` has one `Bond`.

A `RatState` has one `RatMood`.

A user may own one active `Rat`, shared across all guilds.

The persisted rat record retains the guild ID where the rat was created, but that ID is not part of the domain entity
or ownership scope.

A `RatAction` may produce a state transition.

## MVP Exclusions

The MVP domain model MUST NOT include:

- breeding;
- death;
- illness;
- hunger;
- neglect;
- combat;
- injury;
- trading;
- leaderboards;
- gacha;
- room rendering;
- SVG rendering;
- complex economy systems;
- runtime LLM/text generation.

## Open Questions

- Should `Bond` be represented as raw points only, or as a dedicated value object with derived levels?
- Should initial genome generation be fully random, seeded by user/guild ID, or supplied by a deterministic generator
  for
  testability?
- Should `RatState` include timestamps for state drift, or should drift be handled outside the state object?
- Should initial genome generation be fully random, seeded by user/guild ID, or supplied by a deterministic generator
  for
  testability?
- Should `name` be a plain string in MVP, or a validated `RatName` value object?
