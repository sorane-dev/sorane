#!/usr/bin/env node
// SPDX-License-Identifier: MIT OR Apache-2.0
// Post-Quantum Release Artifact Signing & Verification CLI (FIPS 204 / FIPS 205, CNSA 2.0).
// Zero external dependencies: uses Node 24/26 native node:crypto PQC primitives.
//
// Supported algorithms:
//   - ML-DSA-87 (FIPS 204, NIST Category 5, primary release signing key)
//   - SLH-DSA-SHAKE-256f (FIPS 205, NIST Category 5, SHA-2-free hash-based backup key)
//   - SLH-DSA-SHA2-256f (FIPS 205, NIST Category 5, hash-based backup key)

import {
  createHash,
  createPrivateKey,
  createPublicKey,
  generateKeyPairSync,
  sign as cryptoSign,
  timingSafeEqual,
  verify as cryptoVerify,
} from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';
import { pathToFileURL } from 'node:url';

export const RELEASE_PQC_SIG_SCHEMA = 'sorane.release.pqc-sig.v1';
export const RELEASE_PQC_KEYRING_SCHEMA = 'sorane.release.pqc-keyring.v1';
export const VALID_TIERS = new Set(['org-root', 'l0-core', 'l1-service']);
export const VALID_ROLES = new Set(['primary', 'backup']);

const ALG_TO_NODE = Object.freeze({
  'ML-DSA-87': 'ml-dsa-87',
  'SLH-DSA-SHAKE-256f': 'slh-dsa-shake-256f',
  'SLH-DSA-SHA2-256f': 'slh-dsa-sha2-256f',
});

const DOMAIN_PREFIX = Buffer.from(`${RELEASE_PQC_SIG_SCHEMA}\n`, 'utf8');

function normalizeAlg(alg) {
  if (!alg || typeof alg !== 'string' || !Object.hasOwn(ALG_TO_NODE, alg)) {
    throw new Error(
      `Unsupported release PQC signing algorithm: ${String(alg)} ` +
        `(expected ${Object.keys(ALG_TO_NODE).join(', ')})`,
    );
  }
  return alg;
}

function normalizeTier(tier) {
  if (!tier || typeof tier !== 'string' || !VALID_TIERS.has(tier)) {
    throw new Error(
      `Unsupported signing tier: ${String(tier)} (expected ${[...VALID_TIERS].join(', ')})`,
    );
  }
  return tier;
}

function normalizeRole(role) {
  if (!role || typeof role !== 'string' || !VALID_ROLES.has(role)) {
    throw new Error(
      `Unsupported signing role: ${String(role)} (expected ${[...VALID_ROLES].join(', ')})`,
    );
  }
  return role;
}

function constTimeEqualBytes(a, b) {
  if (a.length !== b.length) return false;
  return timingSafeEqual(a, b);
}

function constTimeEqualHex(a, b) {
  if (typeof a !== 'string' || typeof b !== 'string') return false;
  const bufA = Buffer.from(a, 'utf8');
  const bufB = Buffer.from(b, 'utf8');
  return constTimeEqualBytes(bufA, bufB);
}

function computeDigests(subjectBytes) {
  return {
    sha256: createHash('sha256').update(subjectBytes).digest('hex'),
    sha384: createHash('sha384').update(subjectBytes).digest('hex'),
    sha512: createHash('sha512').update(subjectBytes).digest('hex'),
  };
}

function canonicalPayloadBytes({
  alg,
  key_id,
  role,
  sha256,
  sha384,
  sha512,
  signed_at,
  subject_file,
  tier,
}) {
  const canonical = JSON.stringify({
    alg,
    key_id,
    role,
    schema: RELEASE_PQC_SIG_SCHEMA,
    sha256,
    sha384,
    sha512,
    signed_at,
    subject_file,
    tier,
  });
  return Buffer.concat([DOMAIN_PREFIX, Buffer.from(canonical, 'utf8')]);
}

export function generateReleaseKeyPair({
  alg = 'ML-DSA-87',
  keyId,
  tier = 'l0-core',
  role,
} = {}) {
  const normAlg = normalizeAlg(alg);
  const normTier = normalizeTier(tier);
  const normRole = normalizeRole(role || (normAlg === 'ML-DSA-87' ? 'primary' : 'backup'));
  const resolvedKeyId = keyId || `${normTier}-${ALG_TO_NODE[normAlg]}`;
  if (typeof resolvedKeyId !== 'string' || !/^[A-Za-z0-9._:-]+$/.test(resolvedKeyId)) {
    throw new Error(`Invalid key_id: ${String(resolvedKeyId)}`);
  }

  const { publicKey, privateKey } = generateKeyPairSync(ALG_TO_NODE[normAlg]);
  const spkiDer = publicKey.export({ type: 'spki', format: 'der' });
  const pkcs8Der = privateKey.export({ type: 'pkcs8', format: 'der' });

  const publicEntry = {
    key_id: resolvedKeyId,
    tier: normTier,
    alg: normAlg,
    role: normRole,
    spki_b64: spkiDer.toString('base64'),
  };
  const privateEntry = {
    ...publicEntry,
    pkcs8_b64: pkcs8Der.toString('base64'),
  };
  return { publicEntry, privateEntry };
}

function validatePrivateEntry(entry) {
  if (!entry || typeof entry !== 'object') {
    throw new Error('Invalid private key entry (expected JSON object)');
  }
  const alg = normalizeAlg(entry.alg);
  const tier = normalizeTier(entry.tier);
  const role = normalizeRole(entry.role);
  if (typeof entry.key_id !== 'string' || !entry.key_id) {
    throw new Error('Private key entry missing key_id');
  }
  if (typeof entry.spki_b64 !== 'string' || !entry.spki_b64) {
    throw new Error('Private key entry missing spki_b64');
  }
  if (typeof entry.pkcs8_b64 !== 'string' || !entry.pkcs8_b64) {
    throw new Error('Private key entry missing pkcs8_b64');
  }
  return { ...entry, alg, tier, role };
}

function signSingle({ subjectFile, digests, privateEntry, signedAt }) {
  const entry = validatePrivateEntry(privateEntry);
  const privateKey = createPrivateKey({
    key: Buffer.from(entry.pkcs8_b64, 'base64'),
    format: 'der',
    type: 'pkcs8',
  });
  const payload = canonicalPayloadBytes({
    alg: entry.alg,
    key_id: entry.key_id,
    role: entry.role,
    sha256: digests.sha256,
    sha384: digests.sha384,
    sha512: digests.sha512,
    signed_at: signedAt,
    subject_file: subjectFile,
    tier: entry.tier,
  });
  const signature = cryptoSign(null, payload, privateKey);
  return {
    key_id: entry.key_id,
    tier: entry.tier,
    alg: entry.alg,
    role: entry.role,
    spki_b64: entry.spki_b64,
    signature_b64: signature.toString('base64'),
  };
}

export function signReleaseBytes({
  subjectFile,
  subjectBytes,
  privateKey,
  backupPrivateKey = null,
  signedAt = new Date().toISOString(),
}) {
  const name = basename(subjectFile);
  const digests = computeDigests(subjectBytes);
  const signatures = [signSingle({ subjectFile: name, digests, privateEntry: privateKey, signedAt })];
  if (backupPrivateKey) {
    const backupSig = signSingle({
      subjectFile: name,
      digests,
      privateEntry: backupPrivateKey,
      signedAt,
    });
    if (backupSig.key_id === signatures[0].key_id) {
      throw new Error(`Backup key_id must differ from primary key_id (${backupSig.key_id})`);
    }
    signatures.push(backupSig);
  }
  return {
    schema: RELEASE_PQC_SIG_SCHEMA,
    subject_file: name,
    sha256: digests.sha256,
    sha384: digests.sha384,
    sha512: digests.sha512,
    signed_at: signedAt,
    signatures,
  };
}

export function verifyReleaseBytes({
  subjectFile,
  subjectBytes,
  signatureBundle,
  keyring,
  requireAlgs = [],
  requireTier = null,
  minSignatures = 1,
}) {
  if (!signatureBundle || signatureBundle.schema !== RELEASE_PQC_SIG_SCHEMA) {
    return { ok: false, reason: 'invalid_schema' };
  }
  if (subjectFile && signatureBundle.subject_file !== basename(subjectFile)) {
    return { ok: false, reason: 'subject_file_mismatch' };
  }
  if (!keyring || keyring.schema !== RELEASE_PQC_KEYRING_SCHEMA || !Array.isArray(keyring.keys)) {
    return { ok: false, reason: 'invalid_keyring' };
  }
  const keyMap = new Map();
  for (const entry of keyring.keys) {
    if (!entry || typeof entry !== 'object') {
      return { ok: false, reason: 'invalid_keyring_entry' };
    }
    if ('pkcs8_b64' in entry || 'priv' in entry || 'privateKey' in entry) {
      return { ok: false, reason: 'private_key_not_allowed' };
    }
    if (
      typeof entry.key_id !== 'string' ||
      typeof entry.alg !== 'string' ||
      typeof entry.tier !== 'string' ||
      typeof entry.role !== 'string' ||
      typeof entry.spki_b64 !== 'string'
    ) {
      return { ok: false, reason: 'invalid_keyring_entry' };
    }
    if (keyMap.has(entry.key_id)) {
      return { ok: false, reason: 'duplicate_keyring_key_id' };
    }
    keyMap.set(entry.key_id, entry);
  }

  const actual = computeDigests(subjectBytes);
  if (
    !constTimeEqualHex(actual.sha256, signatureBundle.sha256) ||
    !constTimeEqualHex(actual.sha384, signatureBundle.sha384) ||
    !constTimeEqualHex(actual.sha512, signatureBundle.sha512)
  ) {
    return { ok: false, reason: 'digest_mismatch' };
  }

  if (!Array.isArray(signatureBundle.signatures) || signatureBundle.signatures.length === 0) {
    return { ok: false, reason: 'missing_signatures' };
  }

  const seenKeyIds = new Set();
  const verifiedAlgs = new Set();
  const verifiedKeyIds = [];

  for (const sigEntry of signatureBundle.signatures) {
    if (!sigEntry || typeof sigEntry !== 'object' || typeof sigEntry.key_id !== 'string') {
      return { ok: false, reason: 'invalid_signature_entry' };
    }
    if (seenKeyIds.has(sigEntry.key_id)) {
      return { ok: false, reason: 'duplicate_key_id' };
    }
    seenKeyIds.add(sigEntry.key_id);

    const trusted = keyMap.get(sigEntry.key_id);
    if (!trusted) {
      return { ok: false, reason: 'unknown_key_id' };
    }
    if (!Object.hasOwn(ALG_TO_NODE, trusted.alg) || sigEntry.alg !== trusted.alg) {
      return { ok: false, reason: 'algorithm_mismatch' };
    }
    if (sigEntry.tier !== trusted.tier) {
      return { ok: false, reason: 'tier_mismatch' };
    }
    if (requireTier && sigEntry.tier !== requireTier) {
      return { ok: false, reason: 'tier_mismatch' };
    }
    if (sigEntry.role !== trusted.role) {
      return { ok: false, reason: 'role_mismatch' };
    }
    if (typeof sigEntry.spki_b64 !== 'string' || typeof sigEntry.signature_b64 !== 'string') {
      return { ok: false, reason: 'invalid_signature_entry' };
    }

    const trustedSpki = Buffer.from(trusted.spki_b64, 'base64');
    const presentedSpki = Buffer.from(sigEntry.spki_b64, 'base64');
    if (!constTimeEqualBytes(trustedSpki, presentedSpki)) {
      return { ok: false, reason: 'public_key_mismatch' };
    }

    const payload = canonicalPayloadBytes({
      alg: sigEntry.alg,
      key_id: sigEntry.key_id,
      role: sigEntry.role,
      sha256: signatureBundle.sha256,
      sha384: signatureBundle.sha384,
      sha512: signatureBundle.sha512,
      signed_at: signatureBundle.signed_at,
      subject_file: signatureBundle.subject_file,
      tier: sigEntry.tier,
    });

    let valid = false;
    try {
      const publicKey = createPublicKey({ key: trustedSpki, format: 'der', type: 'spki' });
      const sigBytes = Buffer.from(sigEntry.signature_b64, 'base64');
      valid = cryptoVerify(null, payload, publicKey, sigBytes);
    } catch {
      valid = false;
    }
    if (!valid) {
      return { ok: false, reason: 'invalid_signature' };
    }
    verifiedAlgs.add(sigEntry.alg);
    verifiedKeyIds.push(sigEntry.key_id);
  }

  if (verifiedKeyIds.length < minSignatures) {
    return { ok: false, reason: 'insufficient_signatures' };
  }
  for (const required of requireAlgs) {
    if (!verifiedAlgs.has(required)) {
      return { ok: false, reason: 'missing_required_alg', missing_alg: required };
    }
  }
  return { ok: true, verified_key_ids: verifiedKeyIds, verified_algs: [...verifiedAlgs] };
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

function loadJson(path, label) {
  try {
    return JSON.parse(readFileSync(path, 'utf8'));
  } catch (err) {
    throw new Error(`Failed to read ${label} (${path}): ${err instanceof Error ? err.message : String(err)}`);
  }
}

function loadKeyFromArgs(filePath, envName, requiredLabel) {
  if (typeof filePath === 'string' && filePath) {
    return loadJson(filePath, `${requiredLabel} key file`);
  }
  if (typeof envName === 'string' && envName) {
    const raw = process.env[envName];
    if (!raw || !raw.trim()) {
      throw new Error(`Missing ${requiredLabel} key env var: ${envName}`);
    }
    try {
      return JSON.parse(raw);
    } catch {
      throw new Error(`Invalid JSON in ${envName}`);
    }
  }
  return null;
}

function main() {
  const [cmd, ...rest] = process.argv.slice(2);
  const args = parseArgs(rest);

  if (cmd === 'keygen') {
    if (!args['key-file'] || !args['pubkey-file']) {
      throw new Error(
        'Usage: release-pqc-sign.mjs keygen --alg <ML-DSA-87|SLH-DSA-SHAKE-256f|SLH-DSA-SHA2-256f> ' +
          '--key-id <id> --tier <org-root|l0-core|l1-service> --role <primary|backup> ' +
          '--key-file <priv.json> --pubkey-file <keyring.json> [--append]',
      );
    }
    const { publicEntry, privateEntry } = generateReleaseKeyPair({
      alg: args.alg || 'ML-DSA-87',
      keyId: args['key-id'],
      tier: args.tier || 'l0-core',
      role: args.role,
    });
    writeFileSync(args['key-file'], `${JSON.stringify(privateEntry, null, 2)}\n`, {
      mode: 0o600,
      flag: 'wx',
    });

    let keyring = { schema: RELEASE_PQC_KEYRING_SCHEMA, keys: [] };
    if (args.append && existsSync(args['pubkey-file'])) {
      keyring = loadJson(args['pubkey-file'], 'existing keyring');
      if (keyring.schema !== RELEASE_PQC_KEYRING_SCHEMA || !Array.isArray(keyring.keys)) {
        throw new Error(`Existing keyring has unexpected schema: ${args['pubkey-file']}`);
      }
      if (keyring.keys.some((k) => k.key_id === publicEntry.key_id)) {
        throw new Error(`Duplicate key_id in keyring: ${publicEntry.key_id}`);
      }
    }
    keyring.keys.push(publicEntry);
    writeFileSync(args['pubkey-file'], `${JSON.stringify(keyring, null, 2)}\n`, {
      mode: 0o644,
      flag: args.append ? 'w' : 'wx',
    });
    console.log(
      `Generated ${publicEntry.alg} (${publicEntry.role}, tier=${publicEntry.tier}, key_id=${publicEntry.key_id})`,
    );
    return;
  }

  if (cmd === 'sign') {
    if (!args.in || !args.out) {
      throw new Error(
        'Usage: release-pqc-sign.mjs sign --in <file> --out <sig.json> ' +
          '[--key-file <priv.json> | --key-env <VAR>] ' +
          '[--backup-key-file <priv2.json> | --backup-key-env <VAR2>] [--signed-at <iso>]',
      );
    }
    const primaryKey =
      loadKeyFromArgs(args['key-file'], args['key-env'] || 'RELEASE_PQC_SIGNING_KEY_JSON', 'primary');
    if (!primaryKey) {
      throw new Error('Missing primary signing key (--key-file or --key-env)');
    }
    const backupKey = loadKeyFromArgs(args['backup-key-file'], args['backup-key-env'], 'backup');
    const subjectBytes = readFileSync(args.in);
    const bundle = signReleaseBytes({
      subjectFile: args.in,
      subjectBytes,
      privateKey: primaryKey,
      backupPrivateKey: backupKey,
      signedAt: typeof args['signed-at'] === 'string' ? args['signed-at'] : new Date().toISOString(),
    });
    writeFileSync(args.out, `${JSON.stringify(bundle, null, 2)}\n`, 'utf8');
    console.log(
      `Signed ${args.in} (${bundle.signatures.map((s) => `${s.alg}:${s.key_id}`).join(', ')}) -> ${args.out}`,
    );
    return;
  }

  if (cmd === 'verify') {
    if (!args.in || !args.sig || !args['pubkey-file']) {
      throw new Error(
        'Usage: release-pqc-sign.mjs verify --in <file> --sig <sig.json> --pubkey-file <keyring.json> ' +
          '[--require-alg <alg1,alg2>] [--require-tier <tier>] [--min-signatures <n>]',
      );
    }
    const subjectBytes = readFileSync(args.in);
    const signatureBundle = loadJson(args.sig, 'signature bundle');
    const keyring = loadJson(args['pubkey-file'], 'public keyring');
    const requireAlgs =
      typeof args['require-alg'] === 'string' && args['require-alg'].trim()
        ? args['require-alg'].split(',').map((s) => s.trim()).filter(Boolean)
        : [];
    const minSignatures =
      typeof args['min-signatures'] === 'string' ? Number.parseInt(args['min-signatures'], 10) : 1;
    if (!Number.isInteger(minSignatures) || minSignatures < 1) {
      throw new Error(`Invalid --min-signatures: ${String(args['min-signatures'])}`);
    }
    const result = verifyReleaseBytes({
      subjectFile: args.in,
      subjectBytes,
      signatureBundle,
      keyring,
      requireAlgs,
      requireTier: typeof args['require-tier'] === 'string' ? args['require-tier'] : null,
      minSignatures,
    });
    if (!result.ok) {
      console.error(`PQC release signature verification failed: ${result.reason}`);
      process.exit(1);
    }
    console.log(
      `Verified ${args.in} (${result.verified_algs.join(', ')}; keys=${result.verified_key_ids.join(', ')})`,
    );
    return;
  }

  throw new Error('Usage: release-pqc-sign.mjs <keygen|sign|verify> [options]');
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main();
  } catch (err) {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
}
