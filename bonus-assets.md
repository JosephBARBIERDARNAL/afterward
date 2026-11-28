# Bonus assets wanted

Every bonus and technique shows itself in the game (`src/game/tells/`,
`src/game/combat/statuses.rs`), mostly with clips cut from the VFX packs
under `src/assets/packs/` (see "In the game now"). What they do not cover is
under "Still wanted". Send examples (a pack page, a GIF, a sprite sheet) for
any line still wanted and I'll cut it in and iterate.

What the game expects of an effect, so an example can be judged quickly:

- **Pixel art**, crisp, close to the hero's scale: the hero is about 64 px
  tall per H; effects so far are 16–64 px frames.
- **A horizontal strip of frames** (or a sheet I can cut), 6–12 frames,
  played once or looped as noted.
- **White or greyscale** where noted "tinted": the game paints it in a
  path's colour (`paths:` of `config/bonuses.yaml`), so one sheet serves
  several bonuses.
- Transparent background, no baked shadow.

## Still wanted

| What                       | Used by           | Should look like                                                                                          | Size, frames        | Play         |
| -------------------------- | ----------------- | --------------------------------------------------------------------------------------------------------- | ------------------- | ------------ |
| **Grab clip** (the hero)   | Grab              | The arm thrown out and hauling back, in the hero's own style; the `grab` clip is a stand-in cut from an old punch. | the hero's 128 px cells, ~10 | once |
| **Parry clip** (the hero)  | Parry             | A guard snapped up and held; the `guard` sheet of the idle stands in.                                     | the hero's cells, ~4 | once        |
| **Status icons**           | every status      | A flame, a bolt, a drop and a snowflake to sit at the end of the status bars over an enemy.                | 8–10 px, 1          | still, tinted |
| **A fire trail**           | Blazing Dash      | Low flames licking along the floor; the fire shader's patch stands in well enough.                         | ~32×16, 6           | loop         |

## In the game now

Cut by `just vfx` (`scripts/cut_vfx.py`) from the packs kept under
`src/assets/packs/`: AW is `aw_vfx/` (the AW VFX Mega Pack, the base), PVFX is
`pvfx_foundry/` (PVFX Foundry, `strict` tier, for what AW lacks).

| Need                        | Effect used                                   | Shown                                                         |
| --------------------------- | --------------------------------------------- | ------------------------------------------------------------- |
| Burning                     | AW `Fire_BurnStatus`                          | looping over a burning body                                   |
| Poisoned                    | AW `Poison_Bubbles`                           | looping over a poisoned body                                  |
| Frozen                      | AW `Ice_FrozenSparkle`, `Ice_FreezeSnap`      | the snap as it freezes, then the sparkle while it is frozen   |
| Arc                         | AW `Lightning_Arc`                            | stretched from one body to the next                           |
| Bolt                        | AW `Lightning_Strike`                         | called down on a body (Thunder Uppercut, Lightning Rod, Storm) |
| Blasts                      | AW `Fire_Impact`, `Explosion_Electric`, `Explosion_Toxic`, `Ice_Impact` | a power going off round a body           |
| Poison passing on           | AW `Poison_Splash`                            | on the body that takes it                                     |
| Poison cloud                | AW `Smoke_Rising`, tinted green               | looping where the cloud stands                                |
| Seismic Slam                | AW `Ice_SpikeWave`                            | along the floor as the slam lands                             |
| Parry                       | AW `Hit_Parry`                                | over the player as a hit is turned aside                      |
| Stunned                     | AW `Stun_Stars`                               | over a body Grab hauled in                                    |
| Air burst under the feet    | PVFX `impacts/shockwave-ring`                 | mid-air dashes, Double Jump, Parry Wave                       |
| The bonus item taken        | AW `Arcane_Charge`, `Hit_Critical`            | as it gathers itself and gives way                            |
