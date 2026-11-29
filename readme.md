# Train on Time

The Bank of Banksville is opening soon! The shipment of gold to fill the vault
will be there in 20 minutes...

...and that's all the time you need.

Break into the train and steal as much as you can before the train reaches
Banksville! Just becareful of anyone getting in your way. It'd be a shame if the
Looney Crew had the same idea...

## How it Uses SkelForm

All armatures are stored in `/assets` and can be loaded with any SkelForm
version (as of 19/11/26).

These armatures are loaded with `load_from_memory()` instead of the regular
`load()`, as it's a web game and can't load files at runtime. In a desktop game
you'd ideally use `load()`.

During play, most armatures use `animator.rs` and store its animations using the
`Anim` struct:

```rust
pub struct Player {
  pub armature: Armature;
  pub anims: Anims
}

// most animation_controller() calls look like this:
animation_controller(player.armature, player.anims.anims);
```

Check out the `animator.rs` file for an example of a general-purpose animation
controller. Most of it can be applied to any other game.

## Purpose

This game was based on a level for a future 'big' game I had in mind (concept
was breaking into a train to get somewhere far). The initial motivation was
creating a small game/demo to showcase what [SkelForm](https://skelform.org) is
capable of (all in-game animations were made with it). Eventually it turned into
its own thing and I set out to make a real game and learn a lot of things along
the way (game feel, streamlining game mechanics, environmental storytelling,
etc).

## Attributions

- [Train background noise](https://youtube.com/watch?v=EcbqjpBOsmk)
- [Kianko Mochi font](https://dafont.com/kinako-mochi.font)
- [Nandaka Western font](https://dafont.com/nandaka-western.font)
- [Revolver shot sound](https://pixabay.com/sound-effects/film-special-effects-gun-shots-from-a-distance-7-96391/)
- [Revolver cocking sound](https://pixabay.com/sound-effects/film-special-effects-revolvercock1-6924/)
- [Coin/gold pickup sound](https://pixabay.com/sound-effects/film-special-effects-coin-47904/)
- [Glypher Studio](https://www.glyphrstudio.com/) - used to put $ symbol from
  Kinako Mochi into Nandaka Western
