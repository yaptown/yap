#!/usr/bin/env node
// Upload dictionary JSON data to Cloudflare KV, writing only the keys whose
// value changed since the last upload.
// Run after: cargo run --release --bin generate-dictionary-data
// Usage: CLOUDFLARE_API_TOKEN=... CLOUDFLARE_ACCOUNT_ID=... node scripts/upload-dictionary-to-kv.js

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const DATA_DIR = 'static-site/src/data';
const SEARCH_DIR = 'static-site/public/search';
const KV_NAMESPACE_ID = '4f0627a5baf348e19fd656fc0a3896cd';
// What KV holds: for each course, its keys with a hash of each value (all of
// them together pass KV's 25 MB per value). A key that isn't listed may hold
// anything.
const manifestKey = (course) => `meta:dictionary-manifest:${course}`;
// Digest of the manifests, cheap to compare (see --check and --expect below).
const DIGEST_KEY = 'meta:dictionary-digest';
const BATCH_SIZE = 2000; // Max 10000 per CF API call, but every request in flight is held in memory
const MAX_RETRIES = 3;
const CONCURRENCY = 10; // Number of parallel API requests

const API_TOKEN = process.env.CLOUDFLARE_API_TOKEN;
const ACCOUNT_ID = process.env.CLOUDFLARE_ACCOUNT_ID;

if (!API_TOKEN || !ACCOUNT_ID) {
  console.error('CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID must be set');
  process.exit(1);
}

const KV_URL = `https://api.cloudflare.com/client/v4/accounts/${ACCOUNT_ID}/storage/kv/namespaces/${KV_NAMESPACE_ID}`;

const sha256 = (data) => crypto.createHash('sha256').update(data).digest('hex');

// Every KV key and the file that holds its value.
function* entries() {
  yield ['courses', path.join(DATA_DIR, 'courses.json')];

  for (const file of fs.readdirSync(SEARCH_DIR)) {
    if (file.endsWith('.json')) {
      yield [`search:${file.replace('.json', '')}`, path.join(SEARCH_DIR, file)];
    }
  }

  // Files in a course's directory that aren't pages.
  const listings = ['letters', 'top-1000', 'top-1000-words', 'top-1000-phrases'];
  const courses = JSON.parse(fs.readFileSync(path.join(DATA_DIR, 'courses.json'), 'utf-8'));
  for (const { slug } of courses) {
    const courseDir = path.join(DATA_DIR, slug);
    for (const file of fs.readdirSync(courseDir)) {
      if (!file.endsWith('.json')) continue;
      const name = file.replace('.json', '');
      yield [listings.includes(name) ? `${name}:${slug}` : `page:${slug}:${name}`, path.join(courseDir, file)];
    }
    const letterDir = path.join(courseDir, 'letter');
    for (const file of fs.readdirSync(letterDir)) {
      yield [`letter:${slug}:${file.replace('.json', '')}`, path.join(letterDir, file)];
    }
  }
}

// `page:french-to-english:chat` belongs to french-to-english; `courses`, to none.
const courseOf = (key) => key.split(':')[1] ?? 'all';

function localState() {
  const files = new Map([...entries()].sort(([a], [b]) => (a < b ? -1 : 1)));
  const manifests = {};
  for (const [key, file] of files) {
    (manifests[courseOf(key)] ??= {})[key] = sha256(fs.readFileSync(file)).slice(0, 16);
  }
  return { files, manifests, digest: sha256(JSON.stringify(manifests)) };
}

async function kvGet(key) {
  const res = await fetch(`${KV_URL}/values/${encodeURIComponent(key)}`, {
    headers: { 'Authorization': `Bearer ${API_TOKEN}` },
  });
  if (res.status === 404) return null;
  if (!res.ok) throw new Error(`Failed to read ${key}: ${res.status} ${await res.text()}`);
  return await res.text();
}

// `body` is bytes from `encode`, which sit outside the JS heap. As strings, the
// requests in flight filled it.
const encode = (pairs) => Buffer.from(JSON.stringify(pairs));

async function kvBulkPut(body) {
  for (let attempt = 1; ; attempt++) {
    try {
      const res = await fetch(`${KV_URL}/bulk`, {
        method: 'PUT',
        headers: {
          'Authorization': `Bearer ${API_TOKEN}`,
          'Content-Type': 'application/json',
        },
        body,
      });
      // Read even when it isn't needed: an unread response keeps the request,
      // body and all, in memory.
      const reply = await res.text();
      if (res.ok) return;
      throw new Error(`${res.status} ${reply}`);
    } catch (err) {
      if (attempt === MAX_RETRIES) throw new Error(`KV bulk put failed after ${MAX_RETRIES} attempts`, { cause: err });
      console.log(`  Retry ${attempt}/${MAX_RETRIES} (${err.message})...`);
      await new Promise(r => setTimeout(r, 1000 * attempt));
    }
  }
}

// --check: compare the local digest against KV without uploading anything.
// Writes changed=<bool> to $GITHUB_OUTPUT when running in Actions. Fails open:
// if the KV read errors, report "changed" so the deploy uploads rather than
// being blocked.
async function check() {
  const { digest } = localState();
  let remote = null;
  try {
    remote = await kvGet(DIGEST_KEY);
  } catch (err) {
    console.warn(`Could not read ${DIGEST_KEY} (${err.message}); assuming upload is needed`);
  }
  const changed = remote !== digest;
  console.log(`Local digest ${digest}, KV digest ${remote ?? '(none)'} — ${changed ? 'upload needed' : 'data unchanged, upload can be skipped'}`);
  if (process.env.GITHUB_OUTPUT) {
    fs.appendFileSync(process.env.GITHUB_OUTPUT, `changed=${changed}\ndigest=${digest}\n`);
  }
}

// --expect <digest>: fail unless KV still holds this digest. The deploy job
// runs this when the build skipped the upload, since an overlapping deploy
// may have replaced the data in between.
async function expect(digest) {
  const remote = await kvGet(DIGEST_KEY);
  if (remote !== digest) {
    throw new Error(`KV digest is ${remote ?? '(none)'}, but this build expected ${digest}; rerun the workflow`);
  }
  console.log(`KV still holds dictionary digest ${digest}`);
}

const putState = (manifests, digest) => Promise.all([
  ...Object.entries(manifests).map(([course, manifest]) => [manifestKey(course), JSON.stringify(manifest)]),
  [DIGEST_KEY, digest],
].map(([key, value]) => kvBulkPut(encode([{ key, value }]))));

async function main() {
  const { files, manifests, digest } = localState();

  // Unlist what is about to change, so that if this run dies partway the next
  // one writes those keys again.
  const changed = [];
  const unchanged = {};
  for (const [course, manifest] of Object.entries(manifests)) {
    const remote = JSON.parse(await kvGet(manifestKey(course)) ?? '{}');
    unchanged[course] = {};
    for (const [key, hash] of Object.entries(manifest)) {
      if (remote[key] === hash) unchanged[course][key] = hash;
      else changed.push(key);
    }
  }
  console.log(`${changed.length} of ${files.size} keys changed`);
  await putState(unchanged, 'uploading');

  let uploaded = 0;
  const worker = async () => {
    while (changed.length > 0) {
      const batch = changed.splice(0, BATCH_SIZE);
      await kvBulkPut(encode(batch.map(key => ({ key, value: fs.readFileSync(files.get(key), 'utf-8') }))));
      uploaded += batch.length;
      console.log(`  ${uploaded} keys uploaded so far`);
    }
  };
  await Promise.all(Array.from({ length: CONCURRENCY }, worker));

  await putState(manifests, digest);
  console.log(`Done! ${uploaded} keys uploaded to KV (digest ${digest}).`);
}

const expectIndex = process.argv.indexOf('--expect');
(process.argv.includes('--check') ? check()
  : expectIndex !== -1 ? expect(process.argv[expectIndex + 1])
  : main()).catch(err => {
  console.error(err);
  process.exit(1);
});
