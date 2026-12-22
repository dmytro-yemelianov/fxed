# fxed

Retro game sound effects, synthesised in portable Rust. The crate is `rfxr`:
ports of [pfxr](https://github.com/achtaitaipai/pfxr),
[bfxr2](https://github.com/increpare/bfxr2) and bfxr2's Footsteppr model. It is
`no_std` + `alloc`, and its one required dependency is `libm`.

It makes samples and WAV bytes. Playing them is up to you.

## Use

```toml
[dependencies]
rfxr = { git = "https://github.com/dmytro-yemelianov/fxed", rev = "<commit>" }
```

```rust
use rfxr::core::Prng;
use rfxr::pfxr::{mutate, render, sound_from_template, MutationConfig, Template};

let laser = sound_from_template(Template::Laser, 42);
let wav = render(&laser, 44_100, &mut Prng::new(1)).to_wav();

// The same laser, a little different. Go on with one `rng` for more of them.
let mut rng = Prng::new(7);
let variant = mutate(&laser, &mut rng, &MutationConfig::default());
```

A sound designed on pfxr's page can be carried over: `sound_from_query` reads
the value of its `?fx=` parameter.

Render ahead of time, not in an audio callback: pfxr's oscillators build their
wavetables for every render.

## Features

| Feature | Default | Effect |
|---|---|---|
| `std` | yes | Standard library support |
| `pfxr` | yes | The pfxr engine: 22 parameters, 11 templates |
| `bfxr` | no | The bfxr engine |
| `footstep` | no | The Footsteppr engine: five terrains |
| `serde` | no | Serialise sound parameters |
| `embedded` | no | Less heap for microcontrollers. **It changes the output**, see [docs/PARITY.md](docs/PARITY.md) |

## Same seed, same sound

The JavaScript originals call `Math.random` while they render. `rfxr` draws
every random value from a seeded generator, so one seed gives one sound. Output
is compared with the originals in [docs/PARITY.md](docs/PARITY.md).

## Test

```sh
cargo test --features std,pfxr,bfxr,footstep,playback,serde
cargo test --features std,pfxr,bfxr,footstep,playback,serde,embedded
```

Do not use `--all-features` as the parity check: it turns on `embedded`.

## License

MIT. Keep [LICENSE](LICENSE) and [NOTICE](NOTICE), which names the authors of
the originals.
