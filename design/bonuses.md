# Bonuses, rebuilt around Dust

Status: implemented (`combat/dust.rs`, `combat/flecks.rs`, `boss_drops.rs`,
`dust` of `config/gameplay.yaml`, `config/bonuses.yaml`). Numbers are
starting points for playtesting, not tuning. Decided: dust is held in units
(1 to start, up to 3 bought with dust orbs); Release has its own key and lets
every whole unit go; techniques cost dust and keep a short cooldown; dust is
kept from room to room. XP is gone: bosses drop a shard and a dust orb every
time, picked up before the bonus, and the merchant sells dust units, max
health, rerolls, and techniques at 5 shards.

## Why rebuild

Today almost every bonus is either a power riding a move (`trigger: attack`,
`third_hit`, `technique`) or a flat stat bump. Rarity only raises a number.
Bonuses rarely touch each other, so a build is a list, not a machine: there is
no decision during a fight that the build changes.

The fix is one shared resource that every bonus feeds, spends, rewards or
reshapes. Bonuses then combine because they act on the same thing.

## The resource: Dust

The hero is already made of it: they come apart as purple smoke between rooms
(`room_flow.drift`, `#8B5CF6` / `#C4A8FF`) and form out of it on arrival. The
mask is what holds it in. Dust becomes the run's only resource.

One gauge, not two: no mana plus stamina. A melee platformer already asks the
player to watch enemies, their tells and their own position. Dash keeps its
own limits (cooldown and air dashes).

### The loop

| Verb | Base rule (no bonus) |
| --- | --- |
| **Gain** | A blow that lands: +2. A kill: +5. Dashing through an attack that would have hit: +8, once a dash. A unit holds 100. |
| **Hold** | 1 unit to start, up to 3 (Dust Unit at the merchant, 2 then 4 dust orbs; Deep Lungs adds one for a run). The bar under the health bar is split by unit. The more held, the more flecks the hero sheds; brimming (every unit full), they run thick. |
| **Lose** | A wound knocks out 25% of what is held as wisps. They hang near the hero for about 2 s and come back on contact. |
| **Spend** | Release (K, or L2) lets every whole unit go and keeps the rest: with 2.5 units, 2 go. Reach 1.6 / 2.4 / 3.2 H and damage 20 / 45 / 80 by units released. Under a unit it is refused. Techniques cost dust (Slam 25, Grab 20, Pounce 20) on top of a short cooldown. |
| **Between rooms** | Dust is kept from room to room and starts each run at 0. A room's clear does not refill it. |

Base Release matters: without it a run with no techniques bought would have no
way to spend, and the gauge would mean nothing in the first runs.

### Readability

- The amount held is shown by how much the hero sheds. At 100 ("brimming") the
  hero glows a little, and the eye slit catches the light.
- Gaining dust draws motes in toward the hero. Spending it throws them out.
  Losing it scatters wisps.
- An action that is too expensive is refused with a short puff and no
  animation, never with silence.

## How bonuses attach

Every bonus acts on exactly one verb: **Gain**, **Hold**, **Spend** or
**Overflow** (dust gained while full). The bonus screen shows the verb as a
small tag next to the path. A build is good when its bonuses cover the verbs it
leans on.

### The paths, reread

The three paths stay, but each now says what dust becomes:

- **Fire: dust spent slowly.** Burns, trails, damage over time. Rewards holding
  a high gauge.
- **Shock: dust spent in bursts.** Arcs, bolts, instant damage. Rewards cycling
  from empty to full.
- **Body: the vessel.** Capacity, gain rate, what a hit costs. No damage of its
  own.

Duos (`requires_paths`) are where the slow and burst styles meet.

### Rarity changes the rule

A rarer version adds a clause, not only a bigger number. Each bonus has a
common rule. Rare adds a second effect. Legendary changes what the bonus does.
The intermediate rarities still scale the numbers, so the draw table and
`rarities:` keep working.

Example, Fire Fists:

- Common: Attack burns for 2/s.
- Rare: …and each burn tick gives 1 dust.
- Legendary: …and while brimming, the burn spreads to enemies within 1.5 H.

## The pool as built

21 bonuses, against 28 before. Each acts on one verb, tagged on the bonus
screen beside its rarity. A rarer version adds a clause where it says so.

| Path | Bonus | Verb | Rule |
| --- | --- | --- | --- |
| Fire | Fire Fists | Gain | Attack burns. Rare: burn ticks feed Dust. Legendary: brimming, the fire spreads. |
| Fire | Banked Coals | Hold | Holding half your Dust, hits on burning enemies deal more. |
| Fire | Slow Fuse | Spend | Release leaves fire on the floor, longer the more it spent. |
| Fire | Smoulder | Spend | Techniques cost less, and their blows burn. |
| Fire | Pyre | Overflow | Dust gained while brimming stokes every burn. |
| Fire | Combustion | Gain | A burning enemy killed explodes and pays extra Dust. |
| Fire | Inferno | Hold | Legendary. Brimming, burns never go out and grow. |
| Shock | Static Fists | Gain | The 3rd hit pays double Dust and arcs. |
| Shock | Discharge | Spend | Every 25 spent at once throws an arc. |
| Shock | Capacitor | Spend | A brimming Release stuns. Epic: and strikes with lightning. |
| Shock | Conductor | Any | Arcs jump further and to more enemies. |
| Shock | Grounded | Lose | Dust knocked out of you strikes back with lightning. |
| Shock | Storm | Overflow | Legendary. Dust gained while brimming calls lightning. |
| Duo | Plasma | Gain | Arcs burn, and an arc on a burning enemy pays Dust. |
| Duo | Flashover | Spend | A brimming Release sets every burn off at once. |
| Body | Deep Lungs | Hold | Hold more Dust. |
| Body | Hardened | Hold | Holding 30% of your Dust, take less damage. |
| Body | Hungry | Gain | Blows pay more Dust. |
| Body | Tight Seal | Lose | A wound knocks out less, and its wisps hang longer. |
| Body | Breath | Spend | Release heals, the more the fuller. |
| Body | Precision | Gain | More crits, and a crit pays more Dust. |
| Body | Second Wind | Gain | A dash through an attack pays more. Rare: and gives the dash back. |

Gone: Blazing Dash, Spark Dash, Scorched Skin, Static Release, Kindling,
Stoke, Lightning Rod, Overload, Vitality, Thick Skin, Heavy Hands, Quick
Hands, Fleet Feet and Brutality. Hardened stands in for the survivability
Vitality and Thick Skin gave, tied to holding Dust.

The hero's fire is their dust set alight: its effects are turned violet
(`scripts/cut_vfx.py`), and the fire path is drawn in violet too.

## What stays the same

- Rarities, their colours and weights, `owned_weight`, the synergy weighting and
  the untouched-room boost.
- A room's bonus is offered after the last wave. Interact opens the choice.
- Techniques are bought in the Hub and held by every run. They now spend
  dust as well as waiting out a (shorter) cooldown.
- The glossary gains **Dust**, **Release** and **Brimming** (no demos yet).

## Open questions

1. **Healing.** Breath heals on Release; health drops still fall. If Breath
   proves strong, drops could grow rarer.
2. **Name.** "Smoke" matches the drift. "Haze" or "Breath" might read better
   as a gauge.
3. **Boss rooms** offer rarer bonuses today. They could offer a capacity step
   instead (or as well), so the vessel grows with the chapters.
4. **Starting dust.** A run starts empty, so a bought technique waits for a
   few hits. Starting with some may feel better.
