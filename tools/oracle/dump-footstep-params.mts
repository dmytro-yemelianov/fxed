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

const SEEDS = [1, 42, 1337, 11111, 22222, 65535, 2147483647]
const TERRAINS = [0, 1, 2, 3, 4]

const out: Record<number, Record<number, Record<string, number>>> = {}

for (const terrain of TERRAINS) {
  out[terrain] = {}
  for (const seed of SEEDS) {
    shim.installSeededRandom(seed)
    // @ts-ignore - Footsteppr class loaded via eval
    const footstep = new globalThis.Footsteppr()
    footstep.set_param('terrain', terrain)
    out[terrain][seed] = { ...footstep.params }
  }
}

mkdirSync('../../fixtures/footstep', { recursive: true })
writeFileSync('../../fixtures/footstep/params.json', JSON.stringify(out, null, 2))
console.log(`wrote ${Object.keys(out).length} terrains x ${SEEDS.length} seeds`)
