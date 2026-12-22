// Replaces Math.random with rfxr's xorshift128 so the reference engines
// become deterministic and their noise output can be compared to Rust.
// Mirrors crates/rfxr/src/core/prng.rs exactly.

export function makeSeededRandom(seed) {
  let x = seed >>> 0
  let y = 362436069
  let z = 521288629
  let w = 88675123

  const uint32 = () => {
    const t = (x ^ (x << 11)) >>> 0
    x = y
    y = z
    z = w
    w = ((w ^ (w >>> 19)) ^ (t ^ (t >>> 8))) >>> 0
    return (w + 0x80000000) >>> 0
  }

  for (let i = 0; i < 32; i++) {
    uint32()
  }

  // Math.random must return [0, 1). Divide by 2^32 to keep 1.0 unreachable.
  return () => uint32() / 4294967296
}

export function installSeededRandom(seed) {
  Math.random = makeSeededRandom(seed)
}
