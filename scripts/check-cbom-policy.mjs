#!/usr/bin/env node
// SPDX-License-Identifier: MIT OR Apache-2.0
// Stack-wide CycloneDX 1.6 CBOM validator: schema integrity, source coverage drift,
// prohibited weak primitive ban, and 3-stage PQC sunset enforcement (SORANE-SEC-GL SEC-PQC-03).

import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const KEM_MAX_SUNSET = '2031-12-31';
const SIG_MAX_SUNSET = '2035-12-31';
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

const VALID_ASSET_TYPES = new Set(['algorithm', 'certificate', 'protocol', 'related-crypto-material']);
const QUANTUM_VULN_SIG_RE = /^(?:ecdsa|es(?:256|384|512)|ed25519|ed448|eddsa|rs(?:256|384|512)|ps(?:256|384|512)|rsassa|rsa(?:-|$))/i;
const QUANTUM_VULN_KEM_RE = /^(?:x25519|x448|ecdh|dh(?:-|$)|rsa-oaep|rsa-kem|p-?(?:256|384|521))/i;
const PROHIBITED_RE = /\b(?:md5|rc4|arcfour|3des|des-cbc|des-ecb|des-ede3|aes-ecb|aes-(?:128|192|256)-ecb|rsa-?1024)\b/i;
const SHA1_RE = /\bsha-?1\b/i;

const CRYPTO_SOURCE_RE =
  /\b(?:crypto\.subtle\.(?:digest|encrypt|decrypt|sign|verify|deriveBits|deriveKey|generateKey|encapsulateBits|decapsulateBits)|createHash\s*\(|createHmac\s*\(|Aes256Gcm|ChaCha20Poly1305|Camellia256|ml_kem|ml_dsa|slh_dsa|fn_dsa|ml-kem|ml-dsa|slh-dsa|Argon2|argon2::|Hkdf|hkdf::|Sha256|Sha384|Sha512|Sha3_256|rsa::|p256::|p384::|ed25519_dalek|x25519_dalek)\b/;

const DEFAULT_SCAN_DIRS = ['src', 'crates', 'packages', 'protocol', 'worker', 'www'];
const SKIP_DIRS = new Set([
  'node_modules', 'target', 'vendor', '.git', 'dist', 'build', '.build', 'fuzz', 'tests', 'test', 'benches', 'examples', 'design',
]);

function propValue(comp, name) {
  for (const p of comp?.properties || []) {
    if (p?.name === name && typeof p.value === 'string') return p.value;
  }
  return null;
}

function isIgnoredTestPath(relPath) {
  return (
    /(?:^|\/)(?:tests?|__tests__|fixtures|benches|examples|fuzz)\//.test(relPath) ||
    /\.(?:test|spec)\.[cm]?[jt]s$/.test(relPath) ||
    /_test\.(?:rs|go)$/.test(relPath) ||
    /\/tests\.rs$/.test(relPath) ||
    /\.d\.[cm]?ts$/.test(relPath)
  );
}

function walkSources(dir, rootDir, out) {
  if (!existsSync(dir)) return;
  for (const entry of readdirSync(dir)) {
    if (SKIP_DIRS.has(entry)) continue;
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      walkSources(full, rootDir, out);
    } else if (/\.(?:rs|ts|mts|mjs|js)$/.test(entry)) {
      const rel = relative(rootDir, full).replaceAll('\\', '/');
      if (!isIgnoredTestPath(rel)) {
        out.push({ rel, full });
      }
    }
  }
}

export function checkCbomPolicy({
  cbom,
  repoRoot,
  today = new Date().toISOString().slice(0, 10),
  scanDirs = DEFAULT_SCAN_DIRS,
  skipSourceDrift = false,
}) {
  const errors = [];
  if (!cbom || typeof cbom !== 'object') return ['CBOM document must be a JSON object'];
  if (cbom.bomFormat !== 'CycloneDX') errors.push(`bomFormat must be CycloneDX, got ${String(cbom.bomFormat)}`);
  if (cbom.specVersion !== '1.6') errors.push(`specVersion must be 1.6, got ${String(cbom.specVersion)}`);
  if (!Array.isArray(cbom.components) || cbom.components.length === 0) {
    errors.push('components must be a non-empty array');
    return errors;
  }

  const seenRefs = new Set();
  const trackedLocations = new Set();
  const ignoredPaths = new Set(
    (cbom.metadata?.properties || [])
      .filter((p) => p?.name === 'sorane:cbom:ignored-paths' && typeof p.value === 'string')
      .flatMap((p) => p.value.split(',').map((s) => s.trim()).filter(Boolean)),
  );

  for (const comp of cbom.components) {
    const ref = comp?.['bom-ref'];
    if (!ref || typeof ref !== 'string') {
      errors.push(`component missing bom-ref: ${String(comp?.name)}`);
      continue;
    }
    if (seenRefs.has(ref)) errors.push(`duplicate bom-ref: ${ref}`);
    seenRefs.add(ref);

    for (const occ of comp.evidence?.occurrences || []) {
      if (!occ?.location || typeof occ.location !== 'string') {
        errors.push(`${ref}: evidence occurrence missing location`);
        continue;
      }
      const norm = occ.location.replaceAll('\\', '/');
      trackedLocations.add(norm);
      if (repoRoot && !existsSync(join(repoRoot, norm))) {
        errors.push(`${ref}: evidence location does not exist: ${norm}`);
      }
    }

    if (comp.type !== 'cryptographic-asset') continue;
    const cp = comp.cryptoProperties;
    if (!cp || !VALID_ASSET_TYPES.has(cp.assetType)) {
      errors.push(`${ref}: invalid cryptoProperties.assetType`);
      continue;
    }
    if (cp.assetType !== 'algorithm') continue;

    const ap = cp.algorithmProperties || {};
    const primitive = ap.primitive || '';
    const algLabel = String(ap.parameterSetIdentifier || comp.name || '');
    const quarantined =
      propValue(comp, 'sorane:legacy-quarantine') === 'true' ||
      propValue(comp, 'ca:externally-fixed') === 'true';
    const isHybridComponent = propValue(comp, 'send:pqc-category') === 'classical-hybrid-component';
    const migrationDate = propValue(comp, 'ca:target-migration-date');

    if (PROHIBITED_RE.test(algLabel) && !quarantined) {
      errors.push(`${ref}: prohibited weak algorithm '${algLabel}' without sorane:legacy-quarantine=true`);
    }
    if (SHA1_RE.test(algLabel) && !quarantined) {
      errors.push(`${ref}: SHA-1 algorithm '${algLabel}' must set sorane:legacy-quarantine=true`);
    }

    const hasConcreteDate = migrationDate !== null && migrationDate !== 'none' && migrationDate !== 'exception-external';
    if (hasConcreteDate) {
      if (!DATE_RE.test(migrationDate)) {
        errors.push(`${ref}: invalid ca:target-migration-date '${migrationDate}' (expected YYYY-MM-DD, 'none', or 'exception-external')`);
      } else if (today > migrationDate) {
        errors.push(`${ref}: ca:target-migration-date ${migrationDate} has expired (today=${today})`);
      }
    } else if (migrationDate === 'exception-external' && !quarantined) {
      errors.push(`${ref}: ca:target-migration-date=exception-external requires ca:externally-fixed=true or sorane:legacy-quarantine=true`);
    }

    const qLevel = ap.nistQuantumSecurityLevel;
    const isClassicalVuln = !quarantined && !isHybridComponent && (qLevel === undefined || qLevel === 0) &&
      !/ml-dsa|ml-kem|slh-dsa|fn-dsa|x-wing|aes-256|chacha20|camellia-256|sha-?(?:256|384|512)|sha3-|shake|hkdf|hmac-sha|argon2/i.test(algLabel);

    if (
      !quarantined &&
      !isHybridComponent &&
      (primitive === 'kem' || primitive === 'key-agree') &&
      (QUANTUM_VULN_KEM_RE.test(algLabel) || (isClassicalVuln && QUANTUM_VULN_KEM_RE.test(String(comp.name || ''))))
    ) {
      if (!hasConcreteDate) {
        errors.push(`${ref}: quantum-vulnerable KEM/key-agree '${algLabel}' missing ca:target-migration-date (<=${KEM_MAX_SUNSET})`);
      } else if (migrationDate > KEM_MAX_SUNSET) {
        errors.push(`${ref}: KEM/key-agree sunset ${migrationDate} exceeds ${KEM_MAX_SUNSET}`);
      }
    } else if (
      !quarantined &&
      !isHybridComponent &&
      primitive === 'signature' &&
      (QUANTUM_VULN_SIG_RE.test(algLabel) || QUANTUM_VULN_SIG_RE.test(String(comp.name || '')))
    ) {
      if (!hasConcreteDate) {
        errors.push(`${ref}: quantum-vulnerable signature '${algLabel}' missing ca:target-migration-date (<=${SIG_MAX_SUNSET})`);
      } else if (migrationDate > SIG_MAX_SUNSET) {
        errors.push(`${ref}: signature sunset ${migrationDate} exceeds ${SIG_MAX_SUNSET}`);
      }
    }
  }

  if (!skipSourceDrift && repoRoot) {
    const files = [];
    for (const relDir of scanDirs) {
      walkSources(join(repoRoot, relDir), repoRoot, files);
    }
    for (const { rel, full } of files) {
      if (ignoredPaths.has(rel)) continue;
      const content = readFileSync(full, 'utf8');
      if (CRYPTO_SOURCE_RE.test(content) && !trackedLocations.has(rel)) {
        errors.push(`undiscovered crypto source file not in CBOM evidence.occurrences: ${rel}`);
      }
    }
  }

  return errors;
}

function selfTest() {
  const dir = mkdtempSync(join(tmpdir(), 'sorane-cbom-test-'));
  try {
    mkdirSync(join(dir, 'src'), { recursive: true });
    writeFileSync(join(dir, 'src/crypto.rs'), 'use sha2::Sha256;\n', 'utf8');
    const good = {
      bomFormat: 'CycloneDX',
      specVersion: '1.6',
      components: [
        {
          'bom-ref': 'sig-es256',
          type: 'cryptographic-asset',
          name: 'ES256',
          cryptoProperties: {
            assetType: 'algorithm',
            algorithmProperties: { primitive: 'signature', parameterSetIdentifier: 'ES256' },
          },
          evidence: { occurrences: [{ location: 'src/crypto.rs' }] },
          properties: [{ name: 'ca:target-migration-date', value: '2035-12-31' }],
        },
        {
          'bom-ref': 'kem-x25519',
          type: 'cryptographic-asset',
          name: 'X25519',
          cryptoProperties: {
            assetType: 'algorithm',
            algorithmProperties: { primitive: 'key-agree', parameterSetIdentifier: 'X25519' },
          },
          evidence: { occurrences: [{ location: 'src/crypto.rs' }] },
          properties: [{ name: 'ca:target-migration-date', value: '2031-12-31' }],
        },
      ],
    };
    assert.deepEqual(checkCbomPolicy({ cbom: good, repoRoot: dir, today: '2026-12-31' }), []);

    // Missing sunset date fails.
    const noSunset = structuredClone(good);
    noSunset.components[1].properties = [];
    assert.ok(checkCbomPolicy({ cbom: noSunset, repoRoot: dir, today: '2026-12-31' }).some((e) => e.includes('missing ca:target-migration-date')));

    // Expired sunset date fails.
    assert.ok(checkCbomPolicy({ cbom: good, repoRoot: dir, today: '2032-01-01' }).some((e) => e.includes('expired')));

    // Drift detection catches uninventoried file.
    writeFileSync(join(dir, 'src/hidden.rs'), 'use ml_dsa::MlDsa87;\n', 'utf8');
    assert.ok(checkCbomPolicy({ cbom: good, repoRoot: dir, today: '2026-12-31' }).some((e) => e.includes('src/hidden.rs')));

    // Prohibited weak algorithm fails.
    const weak = structuredClone(good);
    weak.components.push({
      'bom-ref': 'bad-md5',
      type: 'cryptographic-asset',
      name: 'MD5',
      cryptoProperties: { assetType: 'algorithm', algorithmProperties: { primitive: 'hash', parameterSetIdentifier: 'MD5' } },
      evidence: { occurrences: [{ location: 'src/hidden.rs' }] },
    });
    assert.ok(checkCbomPolicy({ cbom: weak, repoRoot: dir, today: '2026-12-31' }).some((e) => e.includes('prohibited weak algorithm')));

    console.log('check-cbom-policy self-test: ALL PASSED');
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
  if (!args.cbom) {
    console.error('Usage: check-cbom-policy.mjs --cbom <path> [--repo <dir>] [--today YYYY-MM-DD] [--scan-dirs a,b] [--skip-source-drift]');
    process.exit(2);
  }
  const cbomPath = resolve(args.cbom);
  const repoRoot = resolve(args.repo || '.');
  const cbom = JSON.parse(readFileSync(cbomPath, 'utf8'));
  const scanDirs = typeof args['scan-dirs'] === 'string'
    ? args['scan-dirs'].split(',').map((s) => s.trim()).filter(Boolean)
    : DEFAULT_SCAN_DIRS;
  const errors = checkCbomPolicy({
    cbom,
    repoRoot,
    today: typeof args.today === 'string' ? args.today : undefined,
    scanDirs,
    skipSourceDrift: Boolean(args['skip-source-drift']),
  });
  if (errors.length > 0) {
    console.error(`CBOM policy check failed (${errors.length} error(s)) for ${cbomPath}:`);
    for (const e of errors) console.error(`  - ${e}`);
    process.exit(1);
  }
  console.log(`CBOM policy OK: ${cbomPath} (${cbom.components.length} components)`);
}
