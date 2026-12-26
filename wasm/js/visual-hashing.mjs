// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

// The renderings and the fingerprint check of visual-hashing for JavaScript.
//
// The module holds no code of the renderings: each function passes its
// arguments to the WebAssembly module built from the Rust library and returns
// what that module writes. `visual-hashing.d.mts` states the types.

/** The names of the refusals, by the status number of the WebAssembly module. */
const STATUS = [
  "ok",
  "invalid-utf8",
  "digest-length",
  "symbols-length",
  "length",
  "fingerprint-empty",
  "fingerprint-too-long",
  "fingerprint-mixed-forms",
  "fingerprint-unknown-symbol",
  "fingerprint",
  "label-key-type",
  "label-hash",
  "label",
  "wrong-magic",
  "unsupported-version",
  "wrong-length",
  "payload",
  "scale",
  "captions",
  "memory",
];

const MAX_U32 = 0xffffffff;

/** The largest input the WebAssembly module takes, in bytes: 256 MiB. */
const MAX_INPUT = 2 ** 28;

/** A refusal of the WebAssembly module. */
export class VisualHashingError extends Error {
  constructor(code, message, detail) {
    super(message);
    this.name = "VisualHashingError";
    this.code = code;
    this.detail = detail;
  }
}

function asBytes(value, name) {
  if (value instanceof Uint8Array) {
    return value;
  }
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  }
  if (value instanceof ArrayBuffer) {
    return new Uint8Array(value);
  }
  throw new TypeError(`${name} must be a Uint8Array, an ArrayBuffer or a view of one`);
}

function asText(value, name) {
  if (typeof value !== "string") {
    throw new TypeError(`${name} must be a string`);
  }
  return value;
}

function asCount(value, name) {
  if (typeof value !== "number") {
    throw new TypeError(`${name} must be a number`);
  }
  if (!Number.isInteger(value) || value < 0 || value > MAX_U32) {
    throw new RangeError(`${name} must be an integer from 0 to ${MAX_U32}`);
  }
  return value;
}

function bind(instance) {
  const wasm = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder("utf-8", { fatal: true });

  // The memory can grow during any call, which detaches earlier views, so a
  // view is made at the moment of use.
  const view = (address, length) => new Uint8Array(wasm.memory.buffer, address >>> 0, length);

  function put(slot, bytes) {
    if (bytes.length > MAX_INPUT) {
      throw new RangeError(`an input is at most ${MAX_INPUT} bytes`);
    }
    const address = wasm.vh_input(slot, bytes.length) >>> 0;
    if (address === 0) {
      throw new RangeError(`the module has no memory for an input of ${bytes.length} bytes`);
    }
    view(address, bytes.length).set(bytes);
  }

  const putText = (slot, text) => put(slot, encoder.encode(text));
  const output = () => view(wasm.vh_output_ptr(), wasm.vh_output_len() >>> 0);

  function check(status) {
    if (status !== 0) {
      throw new VisualHashingError(
        STATUS[status] ?? "unknown",
        decoder.decode(output()),
        wasm.vh_detail() >>> 0,
      );
    }
  }

  function text(status) {
    check(status);
    return decoder.decode(output());
  }

  function bytes(status) {
    check(status);
    return output().slice();
  }

  const defaultLength = wasm.vh_default_length() >>> 0;

  function fingerprint(operation) {
    return (data, length = defaultLength) => {
      put(0, asBytes(data, "data"));
      return operation(asCount(length, "length"));
    };
  }

  function mosaicSvg(fromSymbols, source, description) {
    put(0, source);
    if (description === undefined) {
      return text(wasm.vh_mosaic_svg(fromSymbols, 0));
    }
    putText(1, asText(description, "description"));
    return text(wasm.vh_mosaic_svg(fromSymbols, 1));
  }

  return Object.freeze({
    DEFAULT_LENGTH: defaultLength,

    emojihash: fingerprint((length) => text(wasm.vh_emojihash(length))),
    emojihashLabels: fingerprint((length) => text(wasm.vh_emojihash_labels(length))),
    emojihashPairs: fingerprint((length) => text(wasm.vh_emojihash_pairs(length))),
    emojiIndices: fingerprint((length) => bytes(wasm.vh_emoji_indices(length))),

    parseFingerprint(fingerprintText) {
      putText(0, asText(fingerprintText, "fingerprint"));
      return bytes(wasm.vh_parse_fingerprint());
    },

    fingerprintMatches(data, fingerprintText, length = defaultLength) {
      put(0, asBytes(data, "data"));
      putText(1, asText(fingerprintText, "fingerprint"));
      return bytes(wasm.vh_fingerprint_matches(asCount(length, "length")))[0] === 1;
    },

    randomart(data, label = "") {
      put(0, asBytes(data, "data"));
      putText(1, asText(label, "label"));
      return text(wasm.vh_randomart());
    },

    sshRandomart(digest, keyType, keyBits, hashLabel) {
      put(0, asBytes(digest, "digest"));
      putText(1, asText(keyType, "keyType"));
      putText(2, asText(hashLabel, "hashLabel"));
      return text(wasm.vh_ssh_randomart(asCount(keyBits, "keyBits")));
    },

    mosaicSymbols(digest) {
      put(0, asBytes(digest, "digest"));
      return bytes(wasm.vh_mosaic_symbols());
    },

    mosaicSvg(digest, description) {
      return mosaicSvg(0, asBytes(digest, "digest"), description);
    },

    mosaicSvgFromSymbols(symbols, description) {
      return mosaicSvg(1, asBytes(symbols, "symbols"), description);
    },

    qrPayload(digest) {
      put(0, asBytes(digest, "digest"));
      return bytes(wasm.vh_qr_payload());
    },

    qrMask(digest) {
      put(0, asBytes(digest, "digest"));
      return bytes(wasm.vh_qr_mask())[0];
    },

    qrModules(digest) {
      put(0, asBytes(digest, "digest"));
      return bytes(wasm.vh_qr_modules());
    },

    qrSvg(digest, options = {}) {
      const { scale = 0, captions = [] } = options;
      if (!Array.isArray(captions)) {
        throw new TypeError("captions must be an array of strings");
      }
      const lines = captions.map((line, index) => encoder.encode(asText(line, `captions[${index}]`)));
      const packed = new Uint8Array(lines.reduce((total, line) => total + 4 + line.length, 0));
      const lengths = new DataView(packed.buffer);
      let offset = 0;
      for (const line of lines) {
        lengths.setUint32(offset, line.length, true);
        packed.set(line, offset + 4);
        offset += 4 + line.length;
      }
      put(0, asBytes(digest, "digest"));
      put(1, packed);
      return text(wasm.vh_qr_svg(asCount(scale, "scale")));
    },

    parseQrPayload(payload) {
      put(0, asBytes(payload, "payload"));
      return bytes(wasm.vh_qr_parse_payload());
    },
  });
}

/**
 * Instantiate the WebAssembly module and return its functions.
 *
 * `source` is the bytes of `visual_hashing_wasm.wasm`, a compiled
 * `WebAssembly.Module`, or a `Response` or a promise of one, as `fetch` returns.
 */
export async function instantiate(source) {
  const resolved = await source;
  if (resolved instanceof WebAssembly.Module) {
    return bind(new WebAssembly.Instance(resolved, {}));
  }
  if (typeof Response !== "undefined" && resolved instanceof Response) {
    const { instance } = await WebAssembly.instantiateStreaming(resolved, {});
    return bind(instance);
  }
  const { instance } = await WebAssembly.instantiate(resolved, {});
  return bind(instance);
}

/**
 * Instantiate the WebAssembly module without waiting. `source` is the bytes of
 * `visual_hashing_wasm.wasm` or a compiled `WebAssembly.Module`. A browser
 * refuses to compile a large module this way on its main thread.
 */
export function instantiateSync(source) {
  const module = source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source);
  return bind(new WebAssembly.Instance(module, {}));
}
