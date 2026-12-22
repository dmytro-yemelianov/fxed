import { chromium } from 'playwright'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { resolve } from 'node:path'

const SEEDS = [1, 42, 1337]
const TEMPLATES = [
  'DEFAULT', 'PICKUP', 'LASER', 'JUMP', 'FALL', 'POWERUP',
  'EXPLOSION', 'BLIP', 'HIT', 'FART', 'RANDOM',
]

async function main() {
  console.log('starting dump-pfxr-pcm...')
  const bundle = readFileSync(
    resolve('../../refs/pfxr/packages/synth/dist/index.js'),
    'utf8',
  )
  const shim = readFileSync(resolve('seeded-random.mjs'), 'utf8')

  console.log('launching chromium...')
  const browser = await chromium.launch()
  console.log('chromium launched successfully')
  const page = await browser.newPage()

  mkdirSync('../../fixtures/pfxr/pcm', { recursive: true })

  for (const template of TEMPLATES) {
    for (const seed of SEEDS) {
      console.log(`evaluating ${template}-${seed}...`)
      const pcm: number[] = await page.evaluate(
        async ({ bundle, shim, template, seed }) => {
          const mod = await import(
            'data:text/javascript;base64,' + btoa(unescape(encodeURIComponent(bundle)))
          )
          const shimMod = await import(
            'data:text/javascript;base64,' + btoa(unescape(encodeURIComponent(shim)))
          )
          shimMod.installSeededRandom(seed)

          const sound = mod.createSoundFromTemplate(mod.TEMPLATES[template], seed)
          const duration = sound.attackTime + sound.sustainTime + sound.decayTime
          if (duration <= 0) return []

          const ctx = new OfflineAudioContext(1, Math.floor(duration * 44100), 44100)
          shimMod.installSeededRandom(seed)
          mod.playSound(sound, ctx, ctx.destination)
          const rendered = await ctx.startRendering()
          return Array.from(rendered.getChannelData(0))
        },
        { bundle, shim, template, seed },
      )

      const buf = Buffer.alloc(pcm.length * 4)
      pcm.forEach((v, i) => buf.writeFloatLE(v, i * 4))
      writeFileSync(`../../fixtures/pfxr/pcm/${template}-${seed}.f32`, buf)
      console.log(`${template}-${seed}: ${pcm.length} samples`)
    }
  }

  await browser.close()
  console.log('done!')
}

main().catch(err => {
  console.error('dumper error:', err)
  process.exit(1)
})
