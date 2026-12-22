import { writeFileSync, mkdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const REF_DIR = join(import.meta.dirname, '../../refs/bfxr2')
const SHIM_PATH = join(import.meta.dirname, 'seeded-random.mjs')

// Dynamically import seeded random shim
const shim = await import(pathToFileURL(SHIM_PATH).href)

// Set global dependencies
// @ts-ignore
globalThis.SAMPLE_RATE = 44100
// @ts-ignore
globalThis.CONVERSION_FACTOR = (2 * Math.PI) / 44100
// @ts-ignore
globalThis.window = globalThis
// @ts-ignore
globalThis.document = { body: { addEventListener() {}, removeEventListener() {} } }
// @ts-ignore
globalThis.AUDIO_CONTEXT = {
  createBuffer(channels: number, length: number, sampleRate: number) {
    const data = new Float32Array(length)
    return {
      getChannelData() { return data },
      copyToChannel(buf: Float32Array) { data.set(buf) }
    }
  }
}

// Load dependent JS files into global scope
const jsFiles = [
  'js/globals.js',
  'js/audio/audio_globals.js',
  'js/synths/templates.js',
  'js/audio/AKWF.js',
  'js/audio/RealizedSound.js',
  'js/audio/puredata.js',
  'js/audio/puredata_modules.js',
  'js/audio/puredata_parser.js',
  'js/audio/Bfxr_DSP.js',
  'js/synths/SynthBase.js',
  'js/synths/Footsteppr.js',
]

let bundleCode = ''
for (const file of jsFiles) {
  let code = readFileSync(join(REF_DIR, file), 'utf8')
  code = code.replace(/^const /gm, 'var ')
  code = code.replace(/^let /gm, 'var ')
  bundleCode += '\n' + code
}

bundleCode += '\nglobalThis.SynthBase = SynthBase;\nglobalThis.Footsteppr = Footsteppr;\n'

eval.call(globalThis, bundleCode)

const SEEDS = [1, 42, 1337]
const TERRAIN_NAMES = ['snow', 'grass', 'dirt', 'gravel', 'wood']

mkdirSync('../../fixtures/footstep/pcm', { recursive: true })

for (let terrainIdx = 0; terrainIdx < TERRAIN_NAMES.length; terrainIdx++) {
  const tName = TERRAIN_NAMES[terrainIdx]
  for (const seed of SEEDS) {
    // @ts-ignore
    const footstep = new globalThis.Footsteppr()
    footstep.set_param('terrain', terrainIdx)
    shim.installSeededRandom(seed)
    footstep.generate_sound()

    const pcmSamples: Float32Array = footstep.sound.getBuffer()
    const buffer = Buffer.from(pcmSamples.buffer, pcmSamples.byteOffset, pcmSamples.byteLength)
    const outPath = join('../../fixtures/footstep/pcm', `${tName}-${seed}.f32`)
    writeFileSync(outPath, buffer)
    console.log(`wrote ${outPath} (${pcmSamples.length} samples)`)
  }
}
