#!/usr/bin/env node
// SPDX-License-Identifier: MIT OR Apache-2.0
// Self-test for scripts/release-pqc-sign.mjs using temporary keys in os.tmpdir().

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { verifyReleaseBytes } from './release-pqc-sign.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const CLI = join(HERE, 'release-pqc-sign.mjs');

function runCli(args, env = process.env) {
  return execFileSync(process.execPath, [CLI, ...args], {
    encoding: 'utf8',
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
}

function expectCliFail(args, pattern) {
  let failed = false;
  try {
    runCli(args);
  } catch (err) {
    failed = true;
    const stderr = String(err.stderr || err.message || '');
    assert.match(stderr, pattern, `Expected stderr matching ${pattern}, got: ${stderr}`);
  }
  assert.equal(failed, true, `Expected CLI to fail for args: ${args.join(' ')}`);
}

const workDir = mkdtempSync(join(tmpdir(), 'sorane-pqc-test-'));
try {
  const primaryPriv = join(workDir, 'primary.priv.json');
  const backupPriv = join(workDir, 'backup.priv.json');
  const otherPriv = join(workDir, 'other.priv.json');
  const keyring = join(workDir, 'keyring.json');
  const otherKeyring = join(workDir, 'other-keyring.json');
  const subject = join(workDir, 'SHA384SUMS.txt');
  const wrongName = join(workDir, 'SHA256SUMS.txt');
  const singleSig = join(workDir, 'single.sig.json');
  const dualSig = join(workDir, 'dual.sig.json');

  writeFileSync(subject, 'deadbeef  sorane-example-v0.1.0.tar.gz\n', 'utf8');
  writeFileSync(wrongName, 'deadbeef  sorane-example-v0.1.0.tar.gz\n', 'utf8');

  // Generate primary ML-DSA-87 + backup SLH-DSA-SHAKE-256f into one keyring.
  runCli([
    'keygen',
    '--alg', 'ML-DSA-87',
    '--key-id', 'l0-core-primary-2026',
    '--tier', 'l0-core',
    '--role', 'primary',
    '--key-file', primaryPriv,
    '--pubkey-file', keyring,
  ]);
  runCli([
    'keygen',
    '--alg', 'SLH-DSA-SHAKE-256f',
    '--key-id', 'l0-core-backup-2026',
    '--tier', 'l0-core',
    '--role', 'backup',
    '--key-file', backupPriv,
    '--pubkey-file', keyring,
    '--append',
  ]);
  // Generate unrelated keypair for untrusted-key test.
  runCli([
    'keygen',
    '--alg', 'ML-DSA-87',
    '--key-id', 'l0-core-primary-2026',
    '--tier', 'l0-core',
    '--role', 'primary',
    '--key-file', otherPriv,
    '--pubkey-file', otherKeyring,
  ]);

  // Single sign & verify.
  runCli([
    'sign',
    '--in', subject,
    '--out', singleSig,
    '--key-file', primaryPriv,
    '--signed-at', '2026-12-31T00:00:00Z',
  ]);
  runCli([
    'verify',
    '--in', subject,
    '--sig', singleSig,
    '--pubkey-file', keyring,
    '--require-alg', 'ML-DSA-87',
    '--require-tier', 'l0-core',
  ]);

  // Missing required backup alg must fail.
  expectCliFail(
    [
      'verify',
      '--in', subject,
      '--sig', singleSig,
      '--pubkey-file', keyring,
      '--require-alg', 'ML-DSA-87,SLH-DSA-SHAKE-256f',
    ],
    /missing_required_alg/,
  );

  // Dual sign & verify via env vars.
  runCli(
    [
      'sign',
      '--in', subject,
      '--out', dualSig,
      '--key-env', 'TEST_PQC_PRIMARY',
      '--backup-key-env', 'TEST_PQC_BACKUP',
      '--signed-at', '2026-12-31T00:00:00Z',
    ],
    {
      ...process.env,
      TEST_PQC_PRIMARY: readFileSync(primaryPriv, 'utf8'),
      TEST_PQC_BACKUP: readFileSync(backupPriv, 'utf8'),
    },
  );
  runCli([
    'verify',
    '--in', subject,
    '--sig', dualSig,
    '--pubkey-file', keyring,
    '--require-alg', 'ML-DSA-87,SLH-DSA-SHAKE-256f',
    '--require-tier', 'l0-core',
    '--min-signatures', '2',
  ]);

  // Tampered subject bytes -> digest_mismatch.
  const tamperedSubject = join(workDir, 'SHA384SUMS.txt.tampered');
  writeFileSync(tamperedSubject, 'badc0ffe  sorane-example-v0.1.0.tar.gz\n', 'utf8');
  const dualBundle = JSON.parse(readFileSync(dualSig, 'utf8'));
  const trustedRing = JSON.parse(readFileSync(keyring, 'utf8'));
  assert.equal(
    verifyReleaseBytes({
      subjectFile: subject,
      subjectBytes: readFileSync(tamperedSubject),
      signatureBundle: dualBundle,
      keyring: trustedRing,
    }).reason,
    'digest_mismatch',
  );

  // Tampered signature byte -> invalid_signature.
  const badSigBundle = structuredClone(dualBundle);
  const sigBytes = Buffer.from(badSigBundle.signatures[0].signature_b64, 'base64');
  sigBytes[0] ^= 0xff;
  badSigBundle.signatures[0].signature_b64 = sigBytes.toString('base64');
  assert.equal(
    verifyReleaseBytes({
      subjectFile: subject,
      subjectBytes: readFileSync(subject),
      signatureBundle: badSigBundle,
      keyring: trustedRing,
    }).reason,
    'invalid_signature',
  );

  // Wrong/untrusted keyring (same key_id, different SPKI) -> public_key_mismatch.
  expectCliFail(
    [
      'verify',
      '--in', subject,
      '--sig', singleSig,
      '--pubkey-file', otherKeyring,
    ],
    /public_key_mismatch/,
  );

  // Wrong tier -> tier_mismatch.
  expectCliFail(
    [
      'verify',
      '--in', subject,
      '--sig', singleSig,
      '--pubkey-file', keyring,
      '--require-tier', 'l1-service',
    ],
    /tier_mismatch/,
  );

  // Wrong subject filename -> subject_file_mismatch.
  expectCliFail(
    [
      'verify',
      '--in', wrongName,
      '--sig', singleSig,
      '--pubkey-file', keyring,
    ],
    /subject_file_mismatch/,
  );

  // Duplicate key_id -> duplicate_key_id.
  const dupBundle = structuredClone(dualBundle);
  dupBundle.signatures = [dupBundle.signatures[0], dupBundle.signatures[0]];
  assert.equal(
    verifyReleaseBytes({
      subjectFile: subject,
      subjectBytes: readFileSync(subject),
      signatureBundle: dupBundle,
      keyring: trustedRing,
      minSignatures: 2,
    }).reason,
    'duplicate_key_id',
  );

  // Private key material in keyring -> private_key_not_allowed.
  const leakedRing = {
    schema: trustedRing.schema,
    keys: [JSON.parse(readFileSync(primaryPriv, 'utf8'))],
  };
  assert.equal(
    verifyReleaseBytes({
      subjectFile: subject,
      subjectBytes: readFileSync(subject),
      signatureBundle: dualBundle,
      keyring: leakedRing,
    }).reason,
    'private_key_not_allowed',
  );

  // Duplicate key_id on keygen --append must fail.
  expectCliFail(
    [
      'keygen',
      '--alg', 'ML-DSA-87',
      '--key-id', 'l0-core-primary-2026',
      '--tier', 'l0-core',
      '--role', 'primary',
      '--key-file', join(workDir, 'dup.priv.json'),
      '--pubkey-file', keyring,
      '--append',
    ],
    /Duplicate key_id/,
  );

  console.log('release-pqc-sign self-test: ALL PASSED (ML-DSA-87 + SLH-DSA-SHAKE-256f dual-key)');
} finally {
  rmSync(workDir, { recursive: true, force: true });
}
