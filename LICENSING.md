<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# Licensing

`visual-hashing` is offered under **three** open-source licences:

```text
MIT OR Apache-2.0 OR MulanPSL-2.0
```

`OR` means what it says. You choose **one** of the three and comply with that
one; you are not subject to the other two, and you do not need permission to
choose. If you have no preference, `MIT` or `Apache-2.0` is the conventional
choice in the Rust ecosystem and nothing here discourages it.

## Choosing between them

They are all permissive, and for most users the practical difference is small.
Where they differ:

| | MIT | Apache-2.0 | MulanPSL-2.0 |
|---|---|---|---|
| Express patent grant | no | yes | yes |
| Patent grant ends if you sue over patents | — | yes | yes |
| Express trademark grant | no | no (explicitly withheld) | no (explicitly withheld) |
| Must state that you changed files | no | yes | no |
| Governing text | English | English | **bilingual; Chinese prevails** |

**MulanPSL-2.0 §6 states that the licence is published in Chinese and English,
that both versions have equal legal effect, and that where the two conflict,
the Chinese version prevails.** Anyone relying on the English text should know
that it is not the controlling one. This is the reason the licence is worth
naming precisely rather than treating as "another permissive licence".

All three require you to pass the licence on: MulanPSL-2.0 §4 obliges you to
give recipients a copy of the licence and to retain the copyright, patent,
trademark and disclaimer statements in the software, which is the same shape of
obligation MIT and Apache-2.0 impose.

MulanPSL-2.0 is [OSI-approved](https://opensource.org/license/mulanpsl-2-0) and
carries the SPDX identifier `MulanPSL-2.0`.

### The text we ship

`LICENSE-MULAN` (mirrored at `LICENSES/MulanPSL-2.0.txt`) is the official
bilingual text, pinned by digest:

```text
source  https://raw.githubusercontent.com/spdx/license-list-data/main/text/MulanPSL-2.0.txt
sha256  eb7a1d713eb919b146787629e22e4c975cb701f529a65d4d7e0fcd417558bf1c
```

It was taken from the SPDX license-list-data mirror because the canonical host
(`license.coscl.org.cn/MulanPSL2`) was unreachable at adoption time.
`scripts/check-licenses.py` re-verifies the digest on every CI run, so the text
cannot drift without the build noticing.

## 中文说明（许可证摘要）

> 本节为便利性摘要，**不构成许可授权**。授权以 `LICENSE-MIT`、`LICENSE-APACHE`
> 及 `LICENSE-MULAN` 三份许可证文本为准；本摘要如与许可证文本不一致，以许可证
> 文本为准。

`visual-hashing` 以下列三种开源许可证提供：

```text
MIT OR Apache-2.0 OR MulanPSL-2.0
```

`OR` 意为「任选其一」：您选定其中一种后，只需遵守该种许可证，不受另外两种约束，
也无需另行取得许可。

三者的主要差异：

| | MIT | Apache-2.0 | 木兰宽松许可证，第2版 |
|---|---|---|---|
| 明示专利许可 | 无 | 有 | 有（第2条） |
| 提起专利诉讼即终止专利许可 | — | 是 | 是（第2条） |
| 明示商标许可 | 未涉及 | 明确排除 | 明确排除（第3条） |
| 须声明文件已被修改 | 否 | 是 | 否 |
| 文本语言 | 英文 | 英文 | 中英文双语，**以中文版为准** |

木兰宽松许可证第6条规定：「本许可证」以中英文双语表述，中英文版本具有同等法律
效力；如果中英文版本存在任何冲突不一致，**以中文版为准**。因此，阅读英文本的
使用者应注意英文本并非最终依据。

第4条要求：您在任何媒介中重新分发本软件时，必须向接收者提供「本许可证」的副本，
并保留软件中的版权、商标、专利及免责声明。

本仓库所附的 `LICENSE-MULAN`（副本位于 `LICENSES/MulanPSL-2.0.txt`）为官方中英文
双语文本，并以 SHA-256 摘要固定（见上文 *The text we ship*）；持续集成在每次运行
时重新校验该摘要，以确保文本未被改动。

**运行时依赖**：本库没有任何运行时依赖，因此使用本库不会引入第三方的声明义务。

**商标**：Blackcat Informatics® Inc. 为本项目名称及商标的唯一所有人。上述三种
许可证均未授予商标权利。允许「兼容 visual-hashing」一类的指称性使用；不得用于
暗示背书。

中文咨询请访问 <https://blackcatinformatics.cn>。

## Third-party material

**The library has no runtime dependencies at all.** Nothing third-party is
compiled into a build that depends on `visual-hashing`, so there is no
third-party notice obligation attached to using it. `src/blake3.rs` is a
first-party implementation of the part of BLAKE3 this crate needs, written for
that reason; it is not a copy of the BLAKE3 reference implementation.

Development and CI pull in the upstream
[`blake3`](https://crates.io/crates/blake3) crate as a test oracle, along with
its dependencies. Those are **dev-dependencies**: Cargo never builds them for
consumers of this library, and they are not part of anything this project
distributes. They are permissively licensed (`CC0-1.0 OR Apache-2.0 OR
Apache-2.0 WITH LLVM-exception` for `blake3`, `CC0-1.0 OR MIT-0 OR Apache-2.0`
for `constant_time_eq`, `MIT OR Apache-2.0` for the rest), and `deny.toml` holds
the list that CI
enforces.

`src/randomart.rs` implements the walk of OpenSSH's "Drunken Bishop" algorithm
from its description rather than from OpenSSH source. The border texts of
`SshRandomart` follow the behaviour of `fingerprint_randomart` in the OpenSSH
source file `sshkey.c`: the limit above which the key size is left out, and the
length to which a text is cut. Those two numbers and the 15-character output
ramp `" .o+=*BOX@%&#/^"` are functional constants required for the renderings
to match — not copied expression. No OpenSSH code is present in this repository.

`src/qr.rs` implements the QR Code Model 2 symbol of ISO/IEC 18004 for one fixed
profile. The pattern positions, the mask conditions, the format mask and the two
generator polynomials are functional values of that standard. The choice of mask
gives the same result as the
[QR Code generator library](https://www.nayuki.io/page/qr-code-generator-library),
which the conformance check uses as an outside encoder. No code of that library
is present in this repository.

## The conformance vectors

`vectors/` is first-party and carries the same three-licence grant as the code.
The files are generated by `python/scripts/gen_emojihash_vectors.py`,
`python/scripts/gen_randomart_vectors.py`,
`python/scripts/gen_mosaic_vectors.py`,
`python/scripts/gen_qr_vectors.py` and
`python/scripts/gen_ssh_randomart_vectors.py` in this repository, from this
repository's own Python reference implementation. Six files under
`vectors/ssh-randomart` also record a public key made for the purpose and the
text that `ssh-keygen` of OpenSSH prints for it, which the reference reproduces.

Byte-identical copies of the emojihash and randomart vectors are redistributed in
[`purrdf`](https://github.com/Blackcat-Informatics/purrdf) and
[`gmeow-gts`](https://github.com/Blackcat-Informatics/gmeow-gts), which consume
this crate. **This repository is canonical for them.** The broader GTS
conformance corpora carried by those projects (`cose/`, `openpgp/`, `proofs/`,
and others) are not present here and are governed by the GTS program, not by
this file.

## Trademarks

Blackcat Informatics® Inc. is the sole owner of the project name and
trademarks. None of the three licences grants trademark rights — Apache-2.0 and
MulanPSL-2.0 withhold them explicitly, and MIT does not address them.
Nominative references such as "compatible with visual-hashing" are permitted;
uses that imply endorsement are not.

## Contributions

Contributions are accepted under the same terms: **MIT OR Apache-2.0 OR
MulanPSL-2.0**. By contributing, you agree that your contribution may be
distributed under any of the three.
