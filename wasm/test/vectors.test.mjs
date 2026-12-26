// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

// Runs every frozen vector through the built WebAssembly module.
//
// Build the module first:
//
//     cargo build -p visual-hashing-wasm --release --target wasm32-unknown-unknown
//
// then run `node --test wasm/test/vectors.test.mjs`. `VISUAL_HASHING_WASM` names another
// module file.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { instantiate, instantiateSync, VisualHashingError } from "../js/visual-hashing.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const modulePath =
  process.env.VISUAL_HASHING_WASM ??
  join(root, "target", "wasm32-unknown-unknown", "release", "visual_hashing_wasm.wasm");
const vh = await instantiate(readFileSync(modulePath));

const unhex = (text) => Uint8Array.from(Buffer.from(text, "hex"));
const hex = (bytes) => Buffer.from(bytes).toString("hex");

/** The vectors of one directory, each with the name of its file. */
function vectors(kind) {
  const directory = join(root, "vectors", kind);
  return readdirSync(directory)
    .filter((name) => name.endsWith(".json"))
    .sort()
    .map((name) => ({ name: `${kind}/${name}`, v: JSON.parse(readFileSync(join(directory, name), "utf8")) }));
}

/** How each vector directory is checked. A directory without an entry fails the run. */
const checks = {
  emojihash({ v, name }) {
    const data = unhex(v.data);
    assert.equal(vh.emojihash(data, v.length), v.emoji, name);
    assert.equal(vh.emojihashLabels(data, v.length), v.labels, name);
    assert.deepEqual(Array.from(vh.emojiIndices(data, v.length)), v.indices, name);
  },
  randomart({ v, name }) {
    assert.equal(vh.randomart(unhex(v.data), v.label), v.art, name);
  },
  "ssh-randomart"({ v, name }) {
    assert.equal(vh.sshRandomart(unhex(v.digest), v.key_type, v.key_bits, v.hash_label), v.art, name);
  },
  mosaic({ v, name }) {
    const digest = unhex(v.data);
    assert.equal(hex(vh.mosaicSymbols(digest)), v.symbols, name);
    assert.equal(vh.mosaicSvg(digest), v.svg, name);
  },
  "mosaic-symbols"({ v, name }) {
    const description = v.description === "" ? undefined : v.description;
    assert.equal(vh.mosaicSvgFromSymbols(unhex(v.symbols), description), v.svg, name);
  },
  qr({ v, name }) {
    const digest = unhex(v.digest);
    assert.equal(hex(vh.qrPayload(digest)), v.payload, name);
    assert.equal(vh.qrMask(digest), v.mask, name);
    const modules = vh.qrModules(digest);
    const rows = Array.from({ length: 33 }, (_, row) => modules.subarray(row * 33, row * 33 + 33).join(""));
    assert.equal(modules.length, 33 * 33, name);
    assert.equal(rows.join("\n"), v.modules, name);
    assert.equal(vh.qrSvg(digest), v.svg, name);
    assert.equal(hex(vh.parseQrPayload(vh.qrPayload(digest))), v.digest, name);
  },
  "qr-svg"({ v, name }) {
    const captions = [v.caption0, v.caption1, v.caption2].slice(0, v.captions);
    assert.equal(vh.qrSvg(unhex(v.digest), { scale: v.scale, captions }), v.svg, name);
  },
  "qr-payload"({ v, name }) {
    const payload = unhex(v.payload);
    if (v.result === "digest") {
      assert.equal(hex(vh.parseQrPayload(payload)), v.digest, name);
      return;
    }
    assert.throws(
      () => vh.parseQrPayload(payload),
      (error) => error instanceof VisualHashingError && error.code === v.result,
      name,
    );
  },
};

test("every vector directory is checked by the module", () => {
  const directories = readdirSync(join(root, "vectors"), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();
  assert.deepEqual(directories, Object.keys(checks).sort());
  for (const kind of directories) {
    const files = vectors(kind);
    assert.ok(files.length > 0, `vectors/${kind} holds no vector`);
    files.forEach(checks[kind]);
  }
});

test("a fingerprint read back by a person is checked", async () => {
  const key = Uint8Array.of(0, 1, 2, 3);
  assert.equal(vh.DEFAULT_LENGTH, 11);
  assert.equal(vh.emojihash(key), vh.emojihash(key, 11));
  assert.equal(vh.emojihashPairs(key, 3), "🍑 peach, 🦂 scorpion, 🥥 coconut");

  assert.equal(vh.fingerprintMatches(key, vh.emojihash(key)), true);
  assert.equal(vh.fingerprintMatches(key, vh.emojihashLabels(key)), true);
  assert.equal(vh.fingerprintMatches(key, "🍑 🦂 🥥", 3), true);
  assert.equal(vh.fingerprintMatches(key, " Peach, SCORPION coconut ", 3), true);
  assert.equal(vh.fingerprintMatches(key, "peach scorpion crab", 3), false);
  assert.equal(vh.fingerprintMatches(Uint8Array.of(0, 1, 2, 4), "peach scorpion coconut", 3), false);
  // A correct prefix checks fewer bits than the caller asked for and does not match.
  assert.equal(vh.fingerprintMatches(key, "peach scorpion coconut"), false);
  assert.equal(vh.fingerprintMatches(key, "peach", 3), false);

  // A returned array is a copy: the next call does not change it.
  const parsed = vh.parseFingerprint("peach scorpion");
  assert.deepEqual(Array.from(vh.emojiIndices(Uint8Array.of(9), 2)).length, 2);
  assert.deepEqual(parsed, vh.emojiIndices(key, 2));

  // Bytes are read from a view at its own offset, and from a buffer.
  const padded = Uint8Array.of(9, 0, 1, 2, 3, 9);
  assert.equal(vh.emojihash(new DataView(padded.buffer, 1, 4), 3), "🍑 🦂 🥥");
  assert.equal(vh.emojihash(key.buffer, 3), "🍑 🦂 🥥");

  // Each way of naming the module gives an instance of its own with the same output.
  const file = readFileSync(modulePath);
  const fetched = new Response(file, { headers: { "content-type": "application/wasm" } });
  const instances = [
    instantiateSync(file),
    await instantiate(new WebAssembly.Module(file)),
    await instantiate(Promise.resolve(fetched)),
  ];
  for (const instance of instances) {
    assert.equal(instance.emojihash(key, 3), "🍑 🦂 🥥");
  }
});

test("a refused call names its reason and leaves the module usable", () => {
  const digest = new Uint8Array(32);
  const refusal = (call, code, detail) =>
    assert.throws(call, (error) => {
      assert.ok(error instanceof VisualHashingError, String(error));
      assert.equal(error.code, code);
      assert.equal(error.detail, detail);
      assert.notEqual(error.message, "");
      return true;
    });

  refusal(() => vh.emojihash(digest, 1025), "length", 0);
  refusal(() => vh.emojihashPairs(digest, 0), "length", 0);
  refusal(() => vh.emojihashPairs(digest, 65), "length", 0);
  refusal(() => vh.parseFingerprint(" , "), "fingerprint-empty", 0);
  refusal(() => vh.parseFingerprint("pig 🐷"), "fingerprint-mixed-forms", 0);
  refusal(() => vh.parseFingerprint("peach, nothing"), "fingerprint-unknown-symbol", 7);
  refusal(() => vh.parseFingerprint("🍑 ".repeat(65)), "fingerprint-too-long", 0);
  refusal(() => vh.fingerprintMatches(digest, "nothing"), "fingerprint-unknown-symbol", 0);
  refusal(() => vh.fingerprintMatches(digest, "peach", 0), "length", 0);
  refusal(() => vh.sshRandomart(digest, "ED\n25519", 256, "SHA256"), "label-key-type", 2);
  refusal(() => vh.sshRandomart(digest, "ED25519", 256, "SHA\u00e9"), "label-hash", 3);
  refusal(() => vh.mosaicSvg(new Uint8Array(31)), "digest-length", 31);
  refusal(() => vh.mosaicSvgFromSymbols(new Uint8Array(17)), "symbols-length", 17);
  refusal(() => vh.qrSvg(digest, { scale: 65536 }), "scale", 0);
  refusal(() => vh.parseQrPayload(new Uint8Array(3)), "wrong-length", 3);

  assert.throws(() => vh.emojihash("text"), TypeError);
  assert.throws(() => vh.emojihash(digest, 1.5), RangeError);
  assert.throws(() => vh.emojihash(digest, -1), RangeError);
  assert.throws(() => vh.randomart(digest, 7), TypeError);
  assert.throws(() => vh.qrSvg(digest, { captions: "one line" }), TypeError);
  // An input above the limit of 256 MiB is refused before the module takes memory.
  assert.throws(() => vh.emojihash(new Uint8Array(2 ** 28 + 1)), RangeError);

  assert.equal(vh.emojihash(Uint8Array.of(0, 1, 2, 3), 3), "🍑 🦂 🥥");
});
