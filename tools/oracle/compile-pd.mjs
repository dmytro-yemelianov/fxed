import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const REF_DIR = join(import.meta.dirname, '../../refs/bfxr2')

// Set global dependencies
// @ts-ignore
globalThis.SAMPLE_RATE = 44100
// @ts-ignore
globalThis.CONVERSION_FACTOR = (2 * Math.PI) / 44100
// @ts-ignore
globalThis.window = globalThis

const files = [
  'js/globals.js',
  'js/audio/audio_globals.js',
  'js/audio/puredata.js',
  'js/audio/puredata_modules.js',
  'js/audio/puredata_parser.js',
]

let bundleCode = ''
for (const file of files) {
  let code = readFileSync(join(REF_DIR, file), 'utf8')
  code = code.replace(/^const /gm, 'var ')
  code = code.replace(/^let /gm, 'var ')
  bundleCode += '\n' + code
}

bundleCode += '\nglobalThis.pd_compile = pd_compile;\nglobalThis.puredata_modules = puredata_modules;\n'

eval.call(globalThis, bundleCode)

// @ts-ignore
for (const [name, modSrc] of Object.entries(globalThis.puredata_modules)) {
  console.log(`=== TERRAIN: ${name} ===`)
  // @ts-ignore
  const fn = globalThis.pd_compile(modSrc)
  console.log(fn.toString())
  console.log('\n')
}
