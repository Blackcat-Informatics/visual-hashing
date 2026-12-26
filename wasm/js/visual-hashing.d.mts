// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

/**
 * Bytes given to a function: a `Uint8Array`, an `ArrayBuffer` or a view of one,
 * of at most 268435456 bytes.
 */
export type Bytes = Uint8Array | ArrayBuffer | ArrayBufferView;

/** Why the module refused a call. */
export type ErrorCode =
  /** A text is not UTF-8. */
  | "invalid-utf8"
  /** A digest is not 32 bytes; `detail` is its length. */
  | "digest-length"
  /** Mosaic symbols are not 16 bytes; `detail` is their length. */
  | "symbols-length"
  /** A fingerprint length is outside the range the function accepts. */
  | "length"
  /** A fingerprint text holds no symbol. */
  | "fingerprint-empty"
  /** A fingerprint text holds more than 64 symbols. */
  | "fingerprint-too-long"
  /** A fingerprint text mixes emoji and names. */
  | "fingerprint-mixed-forms"
  /** A fingerprint text holds an unknown symbol; `detail` is its byte offset in the UTF-8 text. */
  | "fingerprint-unknown-symbol"
  /** A fingerprint text is refused for another reason. */
  | "fingerprint"
  /** The key type holds a byte that is not printable ASCII; `detail` is its byte offset. */
  | "label-key-type"
  /** The hash label holds a byte that is not printable ASCII; `detail` is its byte offset. */
  | "label-hash"
  /** A label is refused for another reason. */
  | "label"
  /** A payload does not begin with the bytes `B3ID`. */
  | "wrong-magic"
  /** A payload states another version; `detail` is that version. */
  | "unsupported-version"
  /** A payload is not 37 bytes; `detail` is its length. */
  | "wrong-length"
  /** A payload is refused for another reason. */
  | "payload"
  /** A scale is above 65535. */
  | "scale"
  /** The caption lines could not be passed to the module. */
  | "captions"
  /** The module has no memory for the result. */
  | "memory"
  /** A status this file does not name. */
  | "unknown";

/**
 * A refusal of the module. `message` states the reason in English: the text
 * of the Rust error, or of the module for a limit of its own.
 */
export class VisualHashingError extends Error {
  constructor(code: ErrorCode, message: string, detail: number);
  readonly name: "VisualHashingError";
  readonly code: ErrorCode;
  /** The number that `code` documents, or 0. */
  readonly detail: number;
}

/** The size and the caption lines of the picture of a QR code. */
export interface QrSvgOptions {
  /** Pixels for each module, 0 to 65535. 0, the default, states no size. */
  scale?: number;
  /** Lines of text below the symbol. The default is none. */
  captions?: readonly string[];
}

/**
 * The functions of an instantiated module. Each gives the output of the Rust
 * item it names, byte for byte.
 *
 * A function throws `TypeError` or `RangeError` for an argument of the wrong
 * type or range, and `VisualHashingError` when the module refuses the call.
 * A string is passed as UTF-8, so a lone surrogate becomes U+FFFD, and its
 * UTF-8 form is at most 268435456 bytes. A returned array is a copy. A text
 * result longer than the longest string of the host throws the error of the
 * host, and the module stays usable.
 */
export interface VisualHashing {
  /** The conventional fingerprint length, 11. */
  readonly DEFAULT_LENGTH: number;

  /** The text of `emojihash`. `length` is 0 to 1024; 0 gives one symbol. */
  emojihash(data: Bytes, length?: number): string;
  /** The text of `emojihash_labels`. `length` is 0 to 1024; 0 gives one symbol. */
  emojihashLabels(data: Bytes, length?: number): string;
  /** The text of `EmojiHash::paired`, such as `🐷 pig, 🦆 duck`. `length` is 1 to 64. */
  emojihashPairs(data: Bytes, length?: number): string;
  /** The symbols of `emoji_indices`, each 0 to 63. `length` is 0 to 1024; 0 gives one symbol. */
  emojiIndices(data: Bytes, length?: number): Uint8Array;

  /** The symbols of a fingerprint written as emoji or as names, each 0 to 63. */
  parseFingerprint(fingerprint: string): Uint8Array;
  /**
   * Whether a fingerprint written as emoji or as names is the fingerprint of
   * `length` symbols of `data`. A fingerprint of another length does not match,
   * so a correct prefix is `false`. `length` is 1 to 64. Text that is not a
   * fingerprint throws.
   */
  fingerprintMatches(data: Bytes, fingerprint: string, length?: number): boolean;

  /** The text of `randomart`. `data` is meant to be a digest of at most 32 bytes. */
  randomart(data: Bytes, label?: string): string;
  /** The text of `SshRandomart`: the randomart that `ssh-keygen -lv` prints. */
  sshRandomart(digest: Bytes, keyType: string, keyBits: number, hashLabel: string): string;

  /** The 16 symbol bytes of the mosaic of a 32-byte digest. */
  mosaicSymbols(digest: Bytes): Uint8Array;
  /** The SVG text of the mosaic of a 32-byte digest. */
  mosaicSvg(digest: Bytes, description?: string): string;
  /** The SVG text of the mosaic of 16 symbol bytes. */
  mosaicSvgFromSymbols(symbols: Bytes, description?: string): string;

  /** The 37 payload bytes of the QR code of a 32-byte digest. */
  qrPayload(digest: Bytes): Uint8Array;
  /** The mask pattern of the QR code of a 32-byte digest, 0 to 7. */
  qrMask(digest: Bytes): number;
  /**
   * The modules of the QR code of a 32-byte digest: 33 rows of 33, row by row,
   * 1 for a dark module and 0 for a light one.
   */
  qrModules(digest: Bytes): Uint8Array;
  /** The SVG text of the QR code of a 32-byte digest. */
  qrSvg(digest: Bytes, options?: QrSvgOptions): string;
  /** The 32 digest bytes of a scanned payload. */
  parseQrPayload(payload: Bytes): Uint8Array;
}

/**
 * Instantiate the WebAssembly module and return its functions.
 *
 * `source` is the bytes of `visual_hashing_wasm.wasm`, a compiled module, or a
 * `Response` or a promise of one, as `fetch` returns.
 */
export function instantiate(
  source: BufferSource | WebAssembly.Module | Response | PromiseLike<Response>,
): Promise<VisualHashing>;

/**
 * Instantiate the WebAssembly module without waiting. A browser refuses to
 * compile a large module this way on its main thread.
 */
export function instantiateSync(source: BufferSource | WebAssembly.Module): VisualHashing;
