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

// Load dependent JS files into global scope
const jsFiles = [
  'js/globals.js',
  'js/audio/audio_globals.js',
  'js/synths/templates.js',
  'js/audio/AKWF.js',
  'js/audio/RealizedSound.js',
  'js/audio/Bfxr_DSP.js',
  'js/synths/SynthBase.js',
  'js/synths/Bfxr.js',
]

// Concatenate code into one string and eval in global context
let bundleCode = ''
for (const file of jsFiles) {
  let code = readFileSync(join(REF_DIR, file), 'utf8')
  code = code.replace(/^const /gm, 'var ')
  code = code.replace(/^let /gm, 'var ')
  bundleCode += '\n' + code
}

bundleCode += '\nglobalThis.SynthBase = SynthBase;\nglobalThis.Bfxr = Bfxr;\nglobalThis.Bfxr_DSP = Bfxr_DSP;\nglobalThis.AKWF = AKWF;\n'

eval.call(globalThis, bundleCode)

const SEEDS = [1, 42, 1337, 11111, 22222, 65535, 2147483647]
const GENERATORS = [
  'generate_pickup_coin',
  'generate_laser_shoot',
  'generate_explosion',
  'generate_powerup',
  'generate_hit_hurt',
  'generate_jump',
  'generate_blip_select',
  'randomize_params',
]

const out: Record<string, Record<number, Record<string, number>>> = {}

for (const genName of GENERATORS) {
  out[genName] = {}
  for (const seed of SEEDS) {
    // @ts-ignore - Bfxr class loaded via eval
    const bfxr = new globalThis.Bfxr()
    shim.installSeededRandom(seed)
    bfxr[genName]()
    out[genName][seed] = { ...bfxr.params }
  }
}

mkdirSync('../../fixtures/bfxr', { recursive: true })
writeFileSync('../../fixtures/bfxr/params.json', JSON.stringify(out, null, 2))
console.log(`wrote ${Object.keys(out).length} generators x ${SEEDS.length} seeds`)
