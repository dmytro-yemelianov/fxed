import { writeFileSync, mkdirSync } from 'node:fs'
import { TEMPLATES, createSoundFromTemplate } from '../../refs/pfxr/packages/synth/src/templates.ts'

const SEEDS = [1, 42, 1337, 11111, 22222, 65535, 2147483647]
const out: Record<string, Record<number, unknown>> = {}

for (const [name, tpl] of Object.entries(TEMPLATES)) {
  out[name] = {}
  for (const seed of SEEDS) {
    out[name][seed] = createSoundFromTemplate(tpl as never, seed)
  }
}

mkdirSync('../../fixtures/pfxr', { recursive: true })
writeFileSync('../../fixtures/pfxr/params.json', JSON.stringify(out, null, 2))
console.log(`wrote ${Object.keys(out).length} templates x ${SEEDS.length} seeds`)
