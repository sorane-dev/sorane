#!/usr/bin/env node
// SPDX-License-Identifier: MIT OR Apache-2.0
// CycloneDX 1.6 AI BOM (AIBOM) validator enforcing SORANE-SEC-GL SEC-AI-* governance properties.

import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const VALID_EXEC_MODES = new Set(['local-only', 'cloud-zdr', 'hybrid-opt-in']);
const VALID_CLASSIFICATIONS = new Set(['PUBLIC', 'INTERNAL', 'CONFIDENTIAL']);

function prop(comp, name) {
  for (const p of comp?.properties || []) {
    if (p?.name === name && typeof p.value === 'string') return p.value;
  }
  return null;
}

export function checkAibomPolicy({ aibom, repoRoot }) {
  const errors = [];
  if (!aibom || typeof aibom !== 'object') return ['AIBOM must be a JSON object'];
  if (aibom.bomFormat !== 'CycloneDX') errors.push(`bomFormat must be CycloneDX, got ${String(aibom.bomFormat)}`);
  if (aibom.specVersion !== '1.6') errors.push(`specVersion must be 1.6, got ${String(aibom.specVersion)}`);
  if (!Array.isArray(aibom.components) || aibom.components.length === 0) {
    errors.push('components must be a non-empty array');
    return errors;
  }

  const seen = new Set();
  let aiCount = 0;

  for (const comp of aibom.components) {
    const ref = comp?.['bom-ref'];
    if (!ref || typeof ref !== 'string') {
      errors.push('component missing bom-ref');
      continue;
    }
    if (seen.has(ref)) errors.push(`duplicate bom-ref: ${ref}`);
    seen.add(ref);

    const surface = prop(comp, 'sorane:ai:surface');
    if (comp.type === 'machine-learning-model' || surface !== null) {
      aiCount += 1;
      const mode = prop(comp, 'sorane:ai:execution-mode');
      const zdr = prop(comp, 'sorane:ai:zdr-enforced');
      const ceiling = prop(comp, 'sorane:ai:data-classification-ceiling');
      const hitl = prop(comp, 'sorane:ai:human-approval-required');
      const disclosure = prop(comp, 'sorane:ai:disclosure-required');

      if (!mode || !VALID_EXEC_MODES.has(mode)) {
        errors.push(`${ref}: invalid sorane:ai:execution-mode '${String(mode)}'`);
      } else if (mode !== 'local-only' && zdr !== 'true') {
        errors.push(`${ref}: sorane:ai:zdr-enforced must be 'true' when execution-mode=${mode}`);
      }
      if (!ceiling || !VALID_CLASSIFICATIONS.has(ceiling)) {
        errors.push(`${ref}: invalid sorane:ai:data-classification-ceiling '${String(ceiling)}'`);
      }
      if (hitl !== 'true' && hitl !== 'false') {
        errors.push(`${ref}: sorane:ai:human-approval-required must be 'true' or 'false'`);
      }
      if (disclosure !== 'true') {
        errors.push(`${ref}: sorane:ai:disclosure-required must be 'true'`);
      }
    }

    for (const occ of comp.evidence?.occurrences || []) {
      if (!occ?.location || typeof occ.location !== 'string') {
        errors.push(`${ref}: evidence occurrence missing location`);
      } else if (repoRoot && !existsSync(join(repoRoot, occ.location))) {
        errors.push(`${ref}: evidence location does not exist: ${occ.location}`);
      }
    }
  }

  if (aiCount === 0) {
    errors.push('AIBOM must declare at least one machine-learning-model or sorane:ai:surface component');
  }
  return errors;
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), 'sorane-aibom-test-'));
  try {
    mkdirSync(join(dir, 'src'), { recursive: true });
    writeFileSync(join(dir, 'src/ai.rs'), '// ai\n', 'utf8');
    const good = {
      bomFormat: 'CycloneDX',
      specVersion: '1.6',
      components: [
        {
          'bom-ref': 'ai-test',
          type: 'machine-learning-model',
          name: 'Test Model',
          evidence: { occurrences: [{ location: 'src/ai.rs' }] },
          properties: [
            { name: 'sorane:ai:surface', value: 'assistant' },
            { name: 'sorane:ai:execution-mode', value: 'cloud-zdr' },
            { name: 'sorane:ai:zdr-enforced', value: 'true' },
            { name: 'sorane:ai:data-classification-ceiling', value: 'CONFIDENTIAL' },
            { name: 'sorane:ai:human-approval-required', value: 'true' },
            { name: 'sorane:ai:disclosure-required', value: 'true' },
          ],
        },
      ],
    };
    assert.deepEqual(checkAibomPolicy({ aibom: good, repoRoot: dir }), []);

    const noZdr = structuredClone(good);
    noZdr.components[0].properties = noZdr.components[0].properties.filter((p) => p.name !== 'sorane:ai:zdr-enforced');
    assert.ok(checkAibomPolicy({ aibom: noZdr, repoRoot: dir }).some((e) => e.includes('zdr-enforced')));

    const noDisc = structuredClone(good);
    noDisc.components[0].properties = noDisc.components[0].properties.filter((p) => p.name !== 'sorane:ai:disclosure-required');
    assert.ok(checkAibomPolicy({ aibom: noDisc, repoRoot: dir }).some((e) => e.includes('disclosure-required')));

    console.log('check-aibom-policy self-test: ALL PASSED');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (!a.startsWith('--')) continue;
    const key = a.slice(2);
    const next = argv[i + 1];
    if (next === undefined || next.startsWith('--')) {
      args[key] = true;
    } else {
      args[key] = next;
      i++;
    }
  }
  return args;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = parseArgs(process.argv.slice(2));
  if (args['self-test']) {
    selfTest();
    process.exit(0);
  }
  if (!args.aibom) {
    console.error('Usage: check-aibom-policy.mjs --aibom <path> [--repo <dir>]');
    process.exit(2);
  }
  const aibomPath = resolve(args.aibom);
  const repoRoot = resolve(args.repo || '.');
  const aibom = JSON.parse(readFileSync(aibomPath, 'utf8'));
  const errors = checkAibomPolicy({ aibom, repoRoot });
  if (errors.length > 0) {
    console.error(`AIBOM policy check failed (${errors.length} error(s)) for ${aibomPath}:`);
    for (const e of errors) console.error(`  - ${e}`);
    process.exit(1);
  }
  console.log(`AIBOM policy OK: ${aibomPath} (${aibom.components.length} components)`);
}
